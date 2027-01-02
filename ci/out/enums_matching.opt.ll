; ModuleID = 'ci/out/enums_matching.ll'
source_filename = "enums_matching.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxStr = type { i64, i64 }
%ArchxEnum_Shape = type { i64, [4 x i64] }

@.fmt.gprec = private unnamed_addr constant [5 x i8] c"%.*g\00", align 1
@.str.0 = private unnamed_addr constant [14 x i8] c"large-circle:\00", align 4
@.str.1 = private unnamed_addr constant [39 x i8] c"long_region_allocated_shape_identifier\00", align 4
@.fmt.pstr.nl = private unnamed_addr constant [6 x i8] c"%.*s\0A\00", align 1
@.err.bounds = private unnamed_addr constant [63 x i8] c"archx runtime panic: index %lld out of bounds for length %lld\0A\00", align 1
@archx_sub_c5 = private unnamed_addr constant [770 x i8] c"\05\02\06\05\06\02\07\04\04\03\03\05\05\06\02\08\01\07\09\01\04\06\00\05\02\08\06\08\03\05\07\08\00\09\02\02\05\06\05\04\04\05\07\06\07\02\04\02\09\07\02\00\09\00\07\03\06\02\00\07\05\00\02\04\06\01\01\04\09\09\00\08\04\06\06\03\09\09\08\09\05\03\03\07\09\08\03\07\03\08\05\05\09\00\05\02\07\06\01\08\03\07\02\06\08\07\03\00\01\05\04\01\00\01\01\09\08\04\00\05\01\03\01\09\09\01\01\05\05\00\06\06\05\02\01\05\08\05\07\01\07\07\07\06\02\07\09\07\01\00\07\04\06\03\03\05\09\09\06\09\06\04\04\03\07\03\00\02\08\07\07\04\08\00\06\05\06\04\07\08\07\04\02\07\02\09\05\07\03\06\07\07\00\03\07\04\02\05\02\08\09\04\00\09\07\04\02\09\02\03\08\01\03\07\07\02\02\04\03\08\07\00\03\05\07\09\00\08\09\06\01\06\00\05\01\01\00\06\00\01\00\06\00\08\06\03\08\05\04\03\09\08\02\08\03\02\09\00\06\03\09\01\03\04\02\03\08\00\02\07\05\03\03\03\05\07\04\04\08\06\02\02\02\03\03\03\00\07\01\09\04\07\00\01\07\00\01\08\06\02\00\09\07\03\09\01\00\02\07\04\03\09\04\06\02\05\03\00\08\04\03\01\00\05\05\01\01\06\08\03\02\05\05\03\09\05\01\00\08\07\06\02\07\04\01\00\09\06\08\07\04\01\07\05\07\04\02\05\04\02\03\03\06\05\06\01\04\00\08\00\09\00\04\09\08\09\01\03\09\01\04\05\09\09\09\09\00\07\09\02\01\00\08\04\07\02\01\01\00\04\04\04\05\06\05\04\05\00\03\09\02\03\05\05\04\02\09\04\01\09\05\01\07\02\05\04\09\01\03\09\04\02\06\00\01\03\00\06\05\09\03\00\07\08\01\08\06\07\06\08\06\06\05\05\08\05\06\06\02\00\01\07\01\01\09\05\05\06\05\08\03\02\06\02\01\04\07\00\08\09\03\05\08\03\05\01\07\01\03\00\00\04\01\05\01\06\09\06\01\03\07\02\07\09\03\03\07\04\02\01\03\07\08\03\04\08\09\04\06\05\03\05\01\09\00\04\07\08\03\06\00\00\00\05\00\03\02\07\00\03\07\08\09\09\06\05\00\06\03\06\08\01\07\08\08\06\03\00\01\02\08\09\08\04\08\07\06\01\07\01\08\05\04\08\07\02\05\04\00\04\01\01\03\00\09\01\03\01\07\00\00\03\06\02\01\08\07\08\01\08\07\00\01\00\06\09\07\04\07\07\08\09\03\06\09\07\09\03\09\05\05\03\00\01\07\06\05\06\06\02\09\00\03\07\07\01\07\05\04\04\05\09\06\04\06\05\06\09\07\09\07\03\02\09\09\05\03\06\01\06\03\06\03\08\09\09\02\05\06\08\01\05\07\08\00\02\00\07\02\07\00\05\05\07\06\00\00\05\02\08\06\05\08\05\05\02\04\04\06\07\04\02\03\04\01\06\02\00\08\09\05\00\05\06\03\02\07\03\01\02\02\08\06\08\02\09\07\08\06\05\06\07\01\04\04\05\06\04\02\01\04\08\05\04\06\05\06\00\04\09\04\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00"
@archx_sub_bnd = private unnamed_addr constant [751 x i8] c"\02\01\08\02\03\06\03\02\07\06\06\07\02\03\01\09\05\08\09\00\02\03\05\02\01\04\03\09\06\07\03\04\05\04\01\06\02\08\02\02\07\07\03\08\03\01\02\06\09\03\01\05\04\05\08\01\03\01\05\08\02\00\01\02\08\05\00\07\09\04\00\04\02\03\08\06\09\04\09\09\07\06\06\08\04\09\06\08\01\09\07\07\04\05\02\06\03\08\00\09\06\03\01\03\09\08\01\05\05\02\07\00\05\05\05\04\04\02\05\07\05\06\05\09\09\05\05\07\02\00\03\08\02\06\05\02\09\07\08\05\08\08\03\03\06\08\09\08\00\05\03\02\08\06\06\07\09\04\08\04\03\02\07\06\08\01\00\01\09\08\03\02\04\00\08\02\03\07\03\09\03\02\06\03\06\09\07\08\01\08\08\03\05\06\03\02\06\02\01\09\04\02\05\09\03\02\06\04\06\01\09\05\06\08\03\01\01\07\01\09\03\05\06\07\08\04\00\09\04\08\00\03\05\07\05\00\00\03\05\00\00\03\00\04\08\01\09\02\07\06\04\04\01\09\01\06\04\00\08\06\09\05\01\02\06\01\04\00\06\08\07\06\06\06\07\03\02\02\04\03\01\01\06\06\06\01\05\08\05\04\07\03\05\05\03\05\00\04\03\01\05\09\08\06\09\00\00\06\03\07\06\04\02\03\06\07\01\00\04\07\06\00\05\07\07\05\00\03\09\01\06\07\07\06\09\07\00\00\09\03\03\06\03\07\00\05\04\03\09\03\07\05\08\07\03\02\06\02\02\06\06\01\08\02\08\00\02\00\04\05\04\00\07\04\09\09\05\06\09\00\07\07\09\09\09\04\05\08\04\06\00\00\04\07\03\06\05\00\00\02\02\07\02\08\02\07\02\05\06\04\06\06\07\02\02\06\04\07\05\09\07\05\03\06\02\07\09\05\06\04\02\01\03\05\05\01\00\08\07\09\01\05\03\09\00\04\08\03\03\04\03\08\07\02\09\02\03\03\01\05\05\08\05\05\09\07\02\08\02\09\01\01\03\06\00\07\03\00\09\09\06\02\09\06\07\05\08\05\01\00\00\07\05\07\00\08\04\08\05\06\03\06\08\09\06\06\03\02\06\05\06\03\09\01\02\09\04\02\08\07\06\07\05\04\00\07\03\09\01\03\00\00\05\02\05\01\06\03\05\06\03\09\09\04\08\02\00\08\01\03\09\05\03\04\04\08\01\05\00\01\09\04\04\02\09\03\08\05\08\00\09\02\02\09\03\06\02\02\00\07\05\05\01\05\09\05\06\05\03\00\05\01\03\06\00\09\03\09\00\09\03\05\00\00\08\09\03\07\08\03\09\09\01\08\09\08\09\06\09\07\07\01\05\05\03\08\02\03\03\06\04\05\06\08\08\05\08\02\02\07\07\04\03\02\08\02\08\09\08\09\08\01\06\09\09\07\01\08\00\08\01\08\01\09\09\04\06\02\03\09\05\07\03\04\00\01\05\03\06\03\05\07\07\03\03\00\05\02\01\04\08\02\09\07\02\01\02\02\08\03\02\06\01\07\00\03\01\00\09\09\02\05\02\08\01\06\08\06\00\01\01\04\03\04\06\09\03\04\08\02\08\08\00\02\07\02\03\02\06\00\02\09\02\02\08\02\03\00\07\04\02"
@.fmt.i64s = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8
@str.1 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %tmp.i1908 = alloca [12 x i8], align 4
  %sso.i.i738.i = alloca [16 x i8], align 8
  %buf.i739.i = alloca [32 x i8], align 8
  %sso.i.i672.i = alloca [16 x i8], align 8
  %buf.i673.i = alloca [32 x i8], align 8
  %sso.i.i620.i = alloca [16 x i8], align 8
  %buf.i621.i = alloca [64 x i8], align 8
  %sso.i.i576.i = alloca [16 x i8], align 8
  %buf.i577.i = alloca [64 x i8], align 8
  %sso.i.i532.i = alloca [16 x i8], align 8
  %buf.i533.i = alloca [64 x i8], align 8
  %sso.i.i.i = alloca [16 x i8], align 8
  %buf.i.i = alloca [64 x i8], align 8
  %atmp.i453.i = alloca [12 x i8], align 4
  %btmp.i454.i = alloca [12 x i8], align 4
  %out_sso.i455.i = alloca [16 x i8], align 8
  %atmp.i399.i = alloca [12 x i8], align 4
  %out_sso.i401.i = alloca [16 x i8], align 8
  %atmp.i333.i = alloca [12 x i8], align 4
  %btmp.i334.i = alloca [12 x i8], align 4
  %out_sso.i335.i = alloca [16 x i8], align 8
  %atmp.i295.i = alloca [12 x i8], align 4
  %out_sso.i297.i = alloca [16 x i8], align 8
  %btmp.i246.i = alloca [12 x i8], align 4
  %out_sso.i247.sroa.6.sroa.5.sroa.0.i = alloca i56, align 8
  %btmp.i196.i = alloca [12 x i8], align 4
  %out_sso.i197.sroa.6.sroa.5.sroa.0.i = alloca i40, align 8
  %btmp.i159.i = alloca [12 x i8], align 4
  %out_sso.i.sroa.6.sroa.5.sroa.0.i = alloca i40, align 8
  %btmp.i.i = alloca [12 x i8], align 4
  %tmp.i1838 = alloca [12 x i8], align 4
  %sso.i.i1808 = alloca [16 x i8], align 8
  %buf.i1809 = alloca [32 x i8], align 8
  %tmp.i1777 = alloca [12 x i8], align 4
  %sso.i.i1710 = alloca [16 x i8], align 8
  %buf.i1711 = alloca [32 x i8], align 8
  %sso.i.i1679 = alloca [16 x i8], align 8
  %buf.i1680 = alloca [32 x i8], align 8
  %tmp.i1624 = alloca [12 x i8], align 4
  %sso.i.i1557 = alloca [16 x i8], align 8
  %buf.i1558 = alloca [32 x i8], align 8
  %sso.i.i1485 = alloca [16 x i8], align 8
  %buf.i1486 = alloca [32 x i8], align 8
  %sso.i.i1454 = alloca [16 x i8], align 8
  %buf.i1455 = alloca [32 x i8], align 8
  %tmp.i = alloca [12 x i8], align 4
  %sso.i.i1383 = alloca [16 x i8], align 8
  %buf.i1384 = alloca [32 x i8], align 8
  %sso.i.i1325 = alloca [16 x i8], align 8
  %buf.i1326 = alloca [32 x i8], align 8
  %sso.i.i = alloca [16 x i8], align 8
  %buf.i = alloca [32 x i8], align 8
  %btmp.i1271 = alloca [12 x i8], align 4
  %out_sso.i1272.sroa.6.sroa.5 = alloca i32, align 4
  %atmp.i1204 = alloca [12 x i8], align 4
  %btmp.i1205 = alloca [12 x i8], align 4
  %out_sso.i1206 = alloca [16 x i8], align 8
  %atmp.i1150 = alloca [12 x i8], align 4
  %out_sso.i1152 = alloca [16 x i8], align 8
  %btmp.i1097 = alloca [12 x i8], align 4
  %out_sso.i1098.sroa.6.sroa.5.sroa.0 = alloca i48, align 8
  %atmp.i1030 = alloca [12 x i8], align 4
  %btmp.i1031 = alloca [12 x i8], align 4
  %out_sso.i1032 = alloca [16 x i8], align 8
  %atmp.i976 = alloca [12 x i8], align 4
  %out_sso.i978 = alloca [16 x i8], align 8
  %atmp.i922 = alloca [12 x i8], align 4
  %out_sso.i924 = alloca [16 x i8], align 8
  %atmp.i868 = alloca [12 x i8], align 4
  %out_sso.i870 = alloca [16 x i8], align 8
  %atmp.i814 = alloca [12 x i8], align 4
  %out_sso.i816 = alloca [16 x i8], align 8
  %atmp.i760 = alloca [12 x i8], align 4
  %out_sso.i762 = alloca [16 x i8], align 8
  %atmp.i694 = alloca [12 x i8], align 4
  %btmp.i695 = alloca [12 x i8], align 4
  %out_sso.i696 = alloca [16 x i8], align 8
  %atmp.i640 = alloca [12 x i8], align 4
  %out_sso.i642 = alloca [16 x i8], align 8
  %btmp.i587 = alloca [12 x i8], align 4
  %out_sso.i588.sroa.6.sroa.5.sroa.0 = alloca i56, align 8
  %atmp.i520 = alloca [12 x i8], align 4
  %btmp.i521 = alloca [12 x i8], align 4
  %out_sso.i522 = alloca [16 x i8], align 8
  %atmp.i466 = alloca [12 x i8], align 4
  %out_sso.i468 = alloca [16 x i8], align 8
  %atmp.i400 = alloca [12 x i8], align 4
  %btmp.i401 = alloca [12 x i8], align 4
  %out_sso.i402 = alloca [16 x i8], align 8
  %atmp.i362 = alloca [12 x i8], align 4
  %out_sso.i364 = alloca [16 x i8], align 8
  %btmp.i = alloca [12 x i8], align 4
  %out_sso.i.sroa.6.sroa.5.sroa.0 = alloca i48, align 8
  %t0 = tail call noalias align 16 dereferenceable_or_null(40) ptr @malloc(i64 40)
  %t1 = icmp eq ptr %t0, null
  br i1 %t1, label %alloc.oom.1, label %archx_fn_14_enums_matching_11_min_max_sum.exit

alloc.oom.1:                                      ; preds = %entry
  tail call fastcc void @archx_oom_fail()
  unreachable

archx_fn_14_enums_matching_11_min_max_sum.exit:   ; preds = %entry
  store i64 12, ptr %t0, align 16
  %t3 = getelementptr inbounds i64, ptr %t0, i64 1
  store i64 5, ptr %t3, align 8
  %t4 = getelementptr inbounds i64, ptr %t0, i64 2
  store i64 42, ptr %t4, align 16
  %t5 = getelementptr inbounds i64, ptr %t0, i64 3
  store i64 19, ptr %t5, align 8
  %t6 = getelementptr inbounds i64, ptr %t0, i64 4
  store i64 8, ptr %t6, align 16
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i)
  %n32.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 5)
  %len.i1322 = sext i32 %n32.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i)
  %z.i.i = icmp slt i32 %n32.i, 1
  br i1 %z.i.i, label %archx_str_from_int.exit, label %chk_sso.i.i

oom.i.i:                                          ; preds = %alloc_heap.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i:                                      ; preds = %archx_fn_14_enums_matching_11_min_max_sum.exit
  %short.i.i = icmp ult i32 %n32.i, 13
  br i1 %short.i.i, label %pack_sso.i.i, label %alloc_heap.i.i

pack_sso.i.i:                                     ; preds = %chk_sso.i.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i, i8 0, i64 16, i1 false)
  store i32 %n32.i, ptr %sso.i.i, align 8
  %sso.i.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.4.sroa_idx, ptr nonnull align 8 %buf.i, i64 %len.i1322, i1 false)
  %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i = load i64, ptr %sso.i.i, align 8
  %sso.i.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i, i64 8
  %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i = load i64, ptr %sso.i.i.8.sroa_idx, align 8
  %ss0.i.i = insertvalue %ArchxStr poison, i64 %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i, 0
  %ss1.i.i = insertvalue %ArchxStr %ss0.i.i, i64 %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i, 1
  br label %archx_str_from_int.exit

alloc_heap.i.i:                                   ; preds = %chk_sso.i.i
  %hp.i.i = tail call noalias align 16 ptr @malloc(i64 %len.i1322)
  %hnull.i.i = icmp eq ptr %hp.i.i, null
  br i1 %hnull.i.i, label %oom.i.i, label %copy_long.i.i

copy_long.i.i:                                    ; preds = %alloc_heap.i.i
  %hp_i.i.i = ptrtoint ptr %hp.i.i to i64
  %htagged.i.i = or disjoint i64 %hp_i.i.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i, ptr nonnull align 8 %buf.i, i64 %len.i1322, i1 false)
  %pref32.i.i = load i32, ptr %hp.i.i, align 16
  %pref64.i.i = zext i32 %pref32.i.i to i64
  %pref_sh.i.i = shl nuw i64 %pref64.i.i, 32
  %w0_out.i.i = or disjoint i64 %pref_sh.i.i, %len.i1322
  %ls0.i.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i, 0
  %ls1.i.i = insertvalue %ArchxStr %ls0.i.i, i64 %htagged.i.i, 1
  br label %archx_str_from_int.exit

archx_str_from_int.exit:                          ; preds = %archx_fn_14_enums_matching_11_min_max_sum.exit, %pack_sso.i.i, %copy_long.i.i
  %common.ret.op.i.i = phi %ArchxStr [ %ss1.i.i, %pack_sso.i.i ], [ %ls1.i.i, %copy_long.i.i ], [ zeroinitializer, %archx_fn_14_enums_matching_11_min_max_sum.exit ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i)
  %bw0.i = extractvalue %ArchxStr %common.ret.op.i.i, 0
  %bw1.i = extractvalue %ArchxStr %common.ret.op.i.i, 1
  %blen.i = and i64 %bw0.i, 4294967295
  %bz.i = icmp eq i64 %blen.i, 0
  br i1 %bz.i, label %archx_str_concat.exit, label %calc_tot.i

calc_tot.i:                                       ; preds = %archx_str_from_int.exit
  %tot.i = add nuw nsw i64 %blen.i, 6
  %too_big.i = icmp ugt i64 %blen.i, 2147483641
  br i1 %too_big.i, label %oom.i, label %mat_a.i

oom.i:                                            ; preds = %alloc_heap.i, %calc_tot.i
  tail call fastcc void @archx_oom_fail()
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
  %fits_sso.i = icmp ult i64 %blen.i, 7
  br i1 %fits_sso.i, label %build_sso.i, label %alloc_heap.i

build_sso.i:                                      ; preds = %build.i
  store i48 0, ptr %out_sso.i.sroa.6.sroa.5.sroa.0, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i.sroa.6.sroa.5.sroa.0, ptr nonnull align 4 %btmp.i, i64 %blen.i, i1 false)
  %out_sso.i.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i, 8386112018410635264
  %out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.8.rw1.i = load i48, ptr %out_sso.i.sroa.6.sroa.5.sroa.0, align 8
  %out_sso.i.sroa.6.sroa.5.0.insert.ext = zext i48 %out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.8.rw1.i to i64
  %out_sso.i.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i.sroa.6.sroa.5.0.insert.ext, 16
  %out_sso.i.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i.sroa.6.sroa.5.0.insert.shift, 15731
  %rs0.i = insertvalue %ArchxStr poison, i64 %out_sso.i.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i = insertvalue %ArchxStr %rs0.i, i64 %out_sso.i.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit

alloc_heap.i:                                     ; preds = %build.i.thread, %build.i
  %bptr.i2222 = phi ptr [ %blptr.i, %build.i.thread ], [ %btmp.i, %build.i ]
  %hp.i = tail call noalias align 16 ptr @malloc(i64 %tot.i)
  %hnull.i = icmp eq ptr %hp.i, null
  br i1 %hnull.i, label %oom.i, label %copy_long.i

copy_long.i:                                      ; preds = %alloc_heap.i
  %hp_i.i = ptrtoint ptr %hp.i to i64
  %htagged.i = or disjoint i64 %hp_i.i, 1
  store i32 1952543859, ptr %hp.i, align 16
  %atmp.i.sroa.5.0.hp.i.sroa_idx = getelementptr inbounds i8, ptr %hp.i, i64 4
  store i16 15731, ptr %atmp.i.sroa.5.0.hp.i.sroa_idx, align 4
  %dst_b.i = getelementptr inbounds i8, ptr %hp.i, i64 6
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 2 %dst_b.i, ptr nonnull align 1 %bptr.i2222, i64 %blen.i, i1 false)
  %w0_out.i = or disjoint i64 %tot.i, 8386112018410635264
  %ls0.i = insertvalue %ArchxStr poison, i64 %w0_out.i, 0
  %ls1.i = insertvalue %ArchxStr %ls0.i, i64 %htagged.i, 1
  br label %archx_str_concat.exit

archx_str_concat.exit:                            ; preds = %archx_str_from_int.exit, %build_sso.i, %copy_long.i
  %common.ret.op.i = phi %ArchxStr [ %rs1.i, %build_sso.i ], [ %ls1.i, %copy_long.i ], [ { i64 8386112018410635270, i64 15731 }, %archx_str_from_int.exit ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i362)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i364)
  %aw0.i = extractvalue %ArchxStr %common.ret.op.i, 0
  %aw1.i = extractvalue %ArchxStr %common.ret.op.i, 1
  %alen.i = and i64 %aw0.i, 4294967295
  %az.i = icmp eq i64 %alen.i, 0
  br i1 %az.i, label %archx_str_concat.exit399, label %chk_bz.i

chk_bz.i:                                         ; preds = %archx_str_concat.exit
  %tot.i366 = add nuw nsw i64 %alen.i, 1
  %too_big.i367 = icmp ugt i64 %alen.i, 2147483646
  br i1 %too_big.i367, label %oom.i388, label %mat_a.i368

oom.i388:                                         ; preds = %alloc_heap.i374, %chk_bz.i
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i368:                                       ; preds = %chk_bz.i
  %ashort.i = icmp ult i64 %alen.i, 13
  br i1 %ashort.i, label %mat_b.i, label %mat_b.i.thread

mat_b.i.thread:                                   ; preds = %mat_a.i368
  %araw.i = and i64 %aw1.i, -4
  %alptr.i = inttoptr i64 %araw.i to ptr
  br label %alloc_heap.i374

mat_b.i:                                          ; preds = %mat_a.i368
  %ap4.i = lshr i64 %aw0.i, 32
  %ap4_32.i = trunc i64 %ap4.i to i32
  store i32 %ap4_32.i, ptr %atmp.i362, align 4
  %atmp4.i398 = getelementptr inbounds i8, ptr %atmp.i362, i64 4
  store i64 %aw1.i, ptr %atmp4.i398, align 4
  %fits_sso.i373.not = icmp eq i64 %alen.i, 12
  br i1 %fits_sso.i373.not, label %alloc_heap.i374, label %build_sso.i389

build_sso.i389:                                   ; preds = %mat_b.i
  %out_sso8.i390 = getelementptr inbounds i8, ptr %out_sso.i364, i64 8
  %tot32.i391 = trunc i64 %tot.i366 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i364, i8 0, i64 16, i1 false)
  store i32 %tot32.i391, ptr %out_sso.i364, align 8
  %sso_dst_a.i392 = getelementptr inbounds i8, ptr %out_sso.i364, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i392, ptr nonnull align 4 %atmp.i362, i64 %alen.i, i1 false)
  %sso_dst_b.i393 = getelementptr inbounds i8, ptr %sso_dst_a.i392, i64 %alen.i
  store i8 44, ptr %sso_dst_b.i393, align 1
  %rw0.i394 = load i64, ptr %out_sso.i364, align 8
  %rw1.i395 = load i64, ptr %out_sso8.i390, align 8
  %rs0.i396 = insertvalue %ArchxStr poison, i64 %rw0.i394, 0
  %rs1.i397 = insertvalue %ArchxStr %rs0.i396, i64 %rw1.i395, 1
  br label %archx_str_concat.exit399

alloc_heap.i374:                                  ; preds = %mat_b.i.thread, %mat_b.i
  %aptr.i1978 = phi ptr [ %alptr.i, %mat_b.i.thread ], [ %atmp.i362, %mat_b.i ]
  %hp.i375 = tail call noalias align 16 ptr @malloc(i64 %tot.i366)
  %hnull.i376 = icmp eq ptr %hp.i375, null
  br i1 %hnull.i376, label %oom.i388, label %copy_long.i377

copy_long.i377:                                   ; preds = %alloc_heap.i374
  %hp_i.i378 = ptrtoint ptr %hp.i375 to i64
  %htagged.i379 = or disjoint i64 %hp_i.i378, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i375, ptr nonnull align 1 %aptr.i1978, i64 %alen.i, i1 false)
  %dst_b.i380 = getelementptr inbounds i8, ptr %hp.i375, i64 %alen.i
  store i8 44, ptr %dst_b.i380, align 1
  %pref32.i381 = load i32, ptr %hp.i375, align 16
  %pref64.i382 = zext i32 %pref32.i381 to i64
  %pref_sh.i383 = shl nuw i64 %pref64.i382, 32
  %w0_out.i384 = or disjoint i64 %pref_sh.i383, %tot.i366
  %ls0.i385 = insertvalue %ArchxStr poison, i64 %w0_out.i384, 0
  %ls1.i386 = insertvalue %ArchxStr %ls0.i385, i64 %htagged.i379, 1
  br label %archx_str_concat.exit399

archx_str_concat.exit399:                         ; preds = %archx_str_concat.exit, %build_sso.i389, %copy_long.i377
  %common.ret.op.i387 = phi %ArchxStr [ %rs1.i397, %build_sso.i389 ], [ %ls1.i386, %copy_long.i377 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i362)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i364)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1326)
  %n32.i1327 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1326, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 42)
  %len.i1328 = sext i32 %n32.i1327 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1325)
  %z.i.i1329 = icmp slt i32 %n32.i1327, 1
  br i1 %z.i.i1329, label %archx_str_from_int.exit1353, label %chk_sso.i.i1330

oom.i.i1345:                                      ; preds = %alloc_heap.i.i1332
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1330:                                  ; preds = %archx_str_concat.exit399
  %short.i.i1331 = icmp ult i32 %n32.i1327, 13
  br i1 %short.i.i1331, label %pack_sso.i.i1346, label %alloc_heap.i.i1332

pack_sso.i.i1346:                                 ; preds = %chk_sso.i.i1330
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1325, i8 0, i64 16, i1 false)
  store i32 %n32.i1327, ptr %sso.i.i1325, align 8
  %sso.i.i1325.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1325, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1325.4.sroa_idx, ptr nonnull align 8 %buf.i1326, i64 %len.i1328, i1 false)
  %sso.i.i1325.0.sso.i.i1325.0.sso.i.i1325.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1348 = load i64, ptr %sso.i.i1325, align 8
  %sso.i.i1325.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1325, i64 8
  %sso.i.i1325.8.sso.i.i1325.8.sso.i.i1325.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1350 = load i64, ptr %sso.i.i1325.8.sroa_idx, align 8
  %ss0.i.i1351 = insertvalue %ArchxStr poison, i64 %sso.i.i1325.0.sso.i.i1325.0.sso.i.i1325.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1348, 0
  %ss1.i.i1352 = insertvalue %ArchxStr %ss0.i.i1351, i64 %sso.i.i1325.8.sso.i.i1325.8.sso.i.i1325.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1350, 1
  br label %archx_str_from_int.exit1353

alloc_heap.i.i1332:                               ; preds = %chk_sso.i.i1330
  %hp.i.i1333 = tail call noalias align 16 ptr @malloc(i64 %len.i1328)
  %hnull.i.i1334 = icmp eq ptr %hp.i.i1333, null
  br i1 %hnull.i.i1334, label %oom.i.i1345, label %copy_long.i.i1335

copy_long.i.i1335:                                ; preds = %alloc_heap.i.i1332
  %hp_i.i.i1336 = ptrtoint ptr %hp.i.i1333 to i64
  %htagged.i.i1337 = or disjoint i64 %hp_i.i.i1336, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1333, ptr nonnull align 8 %buf.i1326, i64 %len.i1328, i1 false)
  %pref32.i.i1338 = load i32, ptr %hp.i.i1333, align 16
  %pref64.i.i1339 = zext i32 %pref32.i.i1338 to i64
  %pref_sh.i.i1340 = shl nuw i64 %pref64.i.i1339, 32
  %w0_out.i.i1341 = or disjoint i64 %pref_sh.i.i1340, %len.i1328
  %ls0.i.i1342 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1341, 0
  %ls1.i.i1343 = insertvalue %ArchxStr %ls0.i.i1342, i64 %htagged.i.i1337, 1
  br label %archx_str_from_int.exit1353

archx_str_from_int.exit1353:                      ; preds = %archx_str_concat.exit399, %pack_sso.i.i1346, %copy_long.i.i1335
  %common.ret.op.i.i1344 = phi %ArchxStr [ %ss1.i.i1352, %pack_sso.i.i1346 ], [ %ls1.i.i1343, %copy_long.i.i1335 ], [ zeroinitializer, %archx_str_concat.exit399 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1325)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1326)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i400)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i401)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i402)
  %aw0.i403 = extractvalue %ArchxStr %common.ret.op.i387, 0
  %aw1.i404 = extractvalue %ArchxStr %common.ret.op.i387, 1
  %bw0.i405 = extractvalue %ArchxStr %common.ret.op.i.i1344, 0
  %bw1.i406 = extractvalue %ArchxStr %common.ret.op.i.i1344, 1
  %alen.i407 = and i64 %aw0.i403, 4294967295
  %blen.i408 = and i64 %bw0.i405, 4294967295
  %az.i409 = icmp eq i64 %alen.i407, 0
  br i1 %az.i409, label %ret_b_clone.i463, label %chk_bz.i410

ret_b_clone.i463:                                 ; preds = %archx_str_from_int.exit1353
  %long.i1356 = icmp ult i64 %blen.i408, 13
  %tag.i1360 = and i64 %bw1.i406, 3
  %owned.not.i1361 = icmp eq i64 %tag.i1360, 0
  %or.cond = select i1 %long.i1356, i1 true, i1 %owned.not.i1361
  br i1 %or.cond, label %archx_str_concat.exit465, label %dup_heap.i

dup_heap.i:                                       ; preds = %ret_b_clone.i463
  %dst.i = tail call noalias align 16 ptr @malloc(i64 %blen.i408)
  %isnull.i = icmp eq ptr %dst.i, null
  br i1 %isnull.i, label %oom.i1362, label %copy.i

oom.i1362:                                        ; preds = %dup_heap.i
  tail call fastcc void @archx_oom_fail()
  unreachable

copy.i:                                           ; preds = %dup_heap.i
  %src_i.i = and i64 %bw1.i406, -4
  %src.i = inttoptr i64 %src_i.i to ptr
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i, ptr nonnull align 4 %src.i, i64 %blen.i408, i1 false)
  %dst_i.i = ptrtoint ptr %dst.i to i64
  %tagged.i = or disjoint i64 %dst_i.i, 1
  %out.i = insertvalue %ArchxStr %common.ret.op.i.i1344, i64 %tagged.i, 1
  br label %archx_str_concat.exit465

chk_bz.i410:                                      ; preds = %archx_str_from_int.exit1353
  %bz.i411 = icmp eq i64 %blen.i408, 0
  br i1 %bz.i411, label %ret_a_clone.i461, label %calc_tot.i412

ret_a_clone.i461:                                 ; preds = %chk_bz.i410
  %long.i1365 = icmp ult i64 %alen.i407, 13
  %tag.i1369 = and i64 %aw1.i404, 3
  %owned.not.i1370 = icmp eq i64 %tag.i1369, 0
  %or.cond2059 = select i1 %long.i1365, i1 true, i1 %owned.not.i1370
  br i1 %or.cond2059, label %archx_str_concat.exit465, label %dup_heap.i1371

dup_heap.i1371:                                   ; preds = %ret_a_clone.i461
  %dst.i1372 = tail call noalias align 16 ptr @malloc(i64 %alen.i407)
  %isnull.i1373 = icmp eq ptr %dst.i1372, null
  br i1 %isnull.i1373, label %oom.i1380, label %copy.i1374

oom.i1380:                                        ; preds = %dup_heap.i1371
  tail call fastcc void @archx_oom_fail()
  unreachable

copy.i1374:                                       ; preds = %dup_heap.i1371
  %src_i.i1375 = and i64 %aw1.i404, -4
  %src.i1376 = inttoptr i64 %src_i.i1375 to ptr
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1372, ptr nonnull align 4 %src.i1376, i64 %alen.i407, i1 false)
  %dst_i.i1377 = ptrtoint ptr %dst.i1372 to i64
  %tagged.i1378 = or disjoint i64 %dst_i.i1377, 1
  %out.i1379 = insertvalue %ArchxStr %common.ret.op.i387, i64 %tagged.i1378, 1
  br label %archx_str_concat.exit465

calc_tot.i412:                                    ; preds = %chk_bz.i410
  %tot.i413 = add nuw nsw i64 %blen.i408, %alen.i407
  %too_big.i414 = icmp ugt i64 %tot.i413, 2147483647
  br i1 %too_big.i414, label %oom.i443, label %mat_a.i415

oom.i443:                                         ; preds = %alloc_heap.i429, %calc_tot.i412
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i415:                                       ; preds = %calc_tot.i412
  %ashort.i416 = icmp ult i64 %alen.i407, 13
  br i1 %ashort.i416, label %mat_a_short.i457, label %mat_a_long.i417

mat_a_short.i457:                                 ; preds = %mat_a.i415
  %ap4.i458 = lshr i64 %aw0.i403, 32
  %ap4_32.i459 = trunc i64 %ap4.i458 to i32
  store i32 %ap4_32.i459, ptr %atmp.i400, align 4
  %atmp4.i460 = getelementptr inbounds i8, ptr %atmp.i400, i64 4
  store i64 %aw1.i404, ptr %atmp4.i460, align 4
  br label %mat_b.i420

mat_a_long.i417:                                  ; preds = %mat_a.i415
  %araw.i418 = and i64 %aw1.i404, -4
  %alptr.i419 = inttoptr i64 %araw.i418 to ptr
  br label %mat_b.i420

mat_b.i420:                                       ; preds = %mat_a_long.i417, %mat_a_short.i457
  %aptr.i421 = phi ptr [ %atmp.i400, %mat_a_short.i457 ], [ %alptr.i419, %mat_a_long.i417 ]
  %bshort.i422 = icmp ult i64 %blen.i408, 13
  br i1 %bshort.i422, label %mat_b_short.i453, label %mat_b_long.i423

mat_b_short.i453:                                 ; preds = %mat_b.i420
  %bp4.i454 = lshr i64 %bw0.i405, 32
  %bp4_32.i455 = trunc i64 %bp4.i454 to i32
  store i32 %bp4_32.i455, ptr %btmp.i401, align 4
  %btmp4.i456 = getelementptr inbounds i8, ptr %btmp.i401, i64 4
  store i64 %bw1.i406, ptr %btmp4.i456, align 4
  br label %build.i426

mat_b_long.i423:                                  ; preds = %mat_b.i420
  %braw.i424 = and i64 %bw1.i406, -4
  %blptr.i425 = inttoptr i64 %braw.i424 to ptr
  br label %build.i426

build.i426:                                       ; preds = %mat_b_long.i423, %mat_b_short.i453
  %bptr.i427 = phi ptr [ %btmp.i401, %mat_b_short.i453 ], [ %blptr.i425, %mat_b_long.i423 ]
  %fits_sso.i428 = icmp ult i64 %tot.i413, 13
  br i1 %fits_sso.i428, label %build_sso.i444, label %alloc_heap.i429

build_sso.i444:                                   ; preds = %build.i426
  %out_sso8.i445 = getelementptr inbounds i8, ptr %out_sso.i402, i64 8
  %tot32.i446 = trunc i64 %tot.i413 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i402, i8 0, i64 16, i1 false)
  store i32 %tot32.i446, ptr %out_sso.i402, align 8
  %sso_dst_a.i447 = getelementptr inbounds i8, ptr %out_sso.i402, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i447, ptr nonnull align 1 %aptr.i421, i64 %alen.i407, i1 false)
  %sso_dst_b.i448 = getelementptr inbounds i8, ptr %sso_dst_a.i447, i64 %alen.i407
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i448, ptr nonnull align 1 %bptr.i427, i64 %blen.i408, i1 false)
  %rw0.i449 = load i64, ptr %out_sso.i402, align 8
  %rw1.i450 = load i64, ptr %out_sso8.i445, align 8
  %rs0.i451 = insertvalue %ArchxStr poison, i64 %rw0.i449, 0
  %rs1.i452 = insertvalue %ArchxStr %rs0.i451, i64 %rw1.i450, 1
  br label %archx_str_concat.exit465

alloc_heap.i429:                                  ; preds = %build.i426
  %hp.i430 = tail call noalias align 16 ptr @malloc(i64 %tot.i413)
  %hnull.i431 = icmp eq ptr %hp.i430, null
  br i1 %hnull.i431, label %oom.i443, label %copy_long.i432

copy_long.i432:                                   ; preds = %alloc_heap.i429
  %hp_i.i433 = ptrtoint ptr %hp.i430 to i64
  %htagged.i434 = or disjoint i64 %hp_i.i433, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i430, ptr nonnull align 1 %aptr.i421, i64 %alen.i407, i1 false)
  %dst_b.i435 = getelementptr inbounds i8, ptr %hp.i430, i64 %alen.i407
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i435, ptr nonnull align 1 %bptr.i427, i64 %blen.i408, i1 false)
  %pref32.i436 = load i32, ptr %hp.i430, align 16
  %pref64.i437 = zext i32 %pref32.i436 to i64
  %pref_sh.i438 = shl nuw i64 %pref64.i437, 32
  %w0_out.i439 = or disjoint i64 %pref_sh.i438, %tot.i413
  %ls0.i440 = insertvalue %ArchxStr poison, i64 %w0_out.i439, 0
  %ls1.i441 = insertvalue %ArchxStr %ls0.i440, i64 %htagged.i434, 1
  br label %archx_str_concat.exit465

archx_str_concat.exit465:                         ; preds = %copy.i1374, %ret_a_clone.i461, %copy.i, %ret_b_clone.i463, %build_sso.i444, %copy_long.i432
  %common.ret.op.i442 = phi %ArchxStr [ %rs1.i452, %build_sso.i444 ], [ %ls1.i441, %copy_long.i432 ], [ %out.i, %copy.i ], [ %common.ret.op.i.i1344, %ret_b_clone.i463 ], [ %out.i1379, %copy.i1374 ], [ %common.ret.op.i387, %ret_a_clone.i461 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i400)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i401)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i402)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i466)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i468)
  %aw0.i469 = extractvalue %ArchxStr %common.ret.op.i442, 0
  %aw1.i470 = extractvalue %ArchxStr %common.ret.op.i442, 1
  %alen.i471 = and i64 %aw0.i469, 4294967295
  %az.i472 = icmp eq i64 %alen.i471, 0
  br i1 %az.i472, label %archx_str_concat.exit519, label %chk_bz.i473

chk_bz.i473:                                      ; preds = %archx_str_concat.exit465
  %tot.i475 = add nuw nsw i64 %alen.i471, 1
  %too_big.i476 = icmp ugt i64 %alen.i471, 2147483646
  br i1 %too_big.i476, label %oom.i503, label %mat_a.i477

oom.i503:                                         ; preds = %alloc_heap.i489, %chk_bz.i473
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i477:                                       ; preds = %chk_bz.i473
  %ashort.i478 = icmp ult i64 %alen.i471, 13
  br i1 %ashort.i478, label %mat_b.i482, label %mat_b.i482.thread

mat_b.i482.thread:                                ; preds = %mat_a.i477
  %araw.i480 = and i64 %aw1.i470, -4
  %alptr.i481 = inttoptr i64 %araw.i480 to ptr
  br label %alloc_heap.i489

mat_b.i482:                                       ; preds = %mat_a.i477
  %ap4.i514 = lshr i64 %aw0.i469, 32
  %ap4_32.i515 = trunc i64 %ap4.i514 to i32
  store i32 %ap4_32.i515, ptr %atmp.i466, align 4
  %atmp4.i516 = getelementptr inbounds i8, ptr %atmp.i466, i64 4
  store i64 %aw1.i470, ptr %atmp4.i516, align 4
  %fits_sso.i488.not = icmp eq i64 %alen.i471, 12
  br i1 %fits_sso.i488.not, label %alloc_heap.i489, label %build_sso.i504

build_sso.i504:                                   ; preds = %mat_b.i482
  %out_sso8.i505 = getelementptr inbounds i8, ptr %out_sso.i468, i64 8
  %tot32.i506 = trunc i64 %tot.i475 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i468, i8 0, i64 16, i1 false)
  store i32 %tot32.i506, ptr %out_sso.i468, align 8
  %sso_dst_a.i507 = getelementptr inbounds i8, ptr %out_sso.i468, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i507, ptr nonnull align 4 %atmp.i466, i64 %alen.i471, i1 false)
  %sso_dst_b.i508 = getelementptr inbounds i8, ptr %sso_dst_a.i507, i64 %alen.i471
  store i8 44, ptr %sso_dst_b.i508, align 1
  %rw0.i509 = load i64, ptr %out_sso.i468, align 8
  %rw1.i510 = load i64, ptr %out_sso8.i505, align 8
  %rs0.i511 = insertvalue %ArchxStr poison, i64 %rw0.i509, 0
  %rs1.i512 = insertvalue %ArchxStr %rs0.i511, i64 %rw1.i510, 1
  br label %archx_str_concat.exit519

alloc_heap.i489:                                  ; preds = %mat_b.i482.thread, %mat_b.i482
  %aptr.i4831981 = phi ptr [ %alptr.i481, %mat_b.i482.thread ], [ %atmp.i466, %mat_b.i482 ]
  %hp.i490 = tail call noalias align 16 ptr @malloc(i64 %tot.i475)
  %hnull.i491 = icmp eq ptr %hp.i490, null
  br i1 %hnull.i491, label %oom.i503, label %copy_long.i492

copy_long.i492:                                   ; preds = %alloc_heap.i489
  %hp_i.i493 = ptrtoint ptr %hp.i490 to i64
  %htagged.i494 = or disjoint i64 %hp_i.i493, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i490, ptr nonnull align 1 %aptr.i4831981, i64 %alen.i471, i1 false)
  %dst_b.i495 = getelementptr inbounds i8, ptr %hp.i490, i64 %alen.i471
  store i8 44, ptr %dst_b.i495, align 1
  %pref32.i496 = load i32, ptr %hp.i490, align 16
  %pref64.i497 = zext i32 %pref32.i496 to i64
  %pref_sh.i498 = shl nuw i64 %pref64.i497, 32
  %w0_out.i499 = or disjoint i64 %pref_sh.i498, %tot.i475
  %ls0.i500 = insertvalue %ArchxStr poison, i64 %w0_out.i499, 0
  %ls1.i501 = insertvalue %ArchxStr %ls0.i500, i64 %htagged.i494, 1
  br label %archx_str_concat.exit519

archx_str_concat.exit519:                         ; preds = %archx_str_concat.exit465, %build_sso.i504, %copy_long.i492
  %common.ret.op.i502 = phi %ArchxStr [ %rs1.i512, %build_sso.i504 ], [ %ls1.i501, %copy_long.i492 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit465 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i466)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i468)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1384)
  %n32.i1385 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1384, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 86)
  %len.i1386 = sext i32 %n32.i1385 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1383)
  %z.i.i1387 = icmp slt i32 %n32.i1385, 1
  br i1 %z.i.i1387, label %archx_str_from_int.exit1411, label %chk_sso.i.i1388

oom.i.i1403:                                      ; preds = %alloc_heap.i.i1390
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1388:                                  ; preds = %archx_str_concat.exit519
  %short.i.i1389 = icmp ult i32 %n32.i1385, 13
  br i1 %short.i.i1389, label %pack_sso.i.i1404, label %alloc_heap.i.i1390

pack_sso.i.i1404:                                 ; preds = %chk_sso.i.i1388
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1383, i8 0, i64 16, i1 false)
  store i32 %n32.i1385, ptr %sso.i.i1383, align 8
  %sso.i.i1383.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1383, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1383.4.sroa_idx, ptr nonnull align 8 %buf.i1384, i64 %len.i1386, i1 false)
  %sso.i.i1383.0.sso.i.i1383.0.sso.i.i1383.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1406 = load i64, ptr %sso.i.i1383, align 8
  %sso.i.i1383.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1383, i64 8
  %sso.i.i1383.8.sso.i.i1383.8.sso.i.i1383.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1408 = load i64, ptr %sso.i.i1383.8.sroa_idx, align 8
  %ss0.i.i1409 = insertvalue %ArchxStr poison, i64 %sso.i.i1383.0.sso.i.i1383.0.sso.i.i1383.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1406, 0
  %ss1.i.i1410 = insertvalue %ArchxStr %ss0.i.i1409, i64 %sso.i.i1383.8.sso.i.i1383.8.sso.i.i1383.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1408, 1
  br label %archx_str_from_int.exit1411

alloc_heap.i.i1390:                               ; preds = %chk_sso.i.i1388
  %hp.i.i1391 = tail call noalias align 16 ptr @malloc(i64 %len.i1386)
  %hnull.i.i1392 = icmp eq ptr %hp.i.i1391, null
  br i1 %hnull.i.i1392, label %oom.i.i1403, label %copy_long.i.i1393

copy_long.i.i1393:                                ; preds = %alloc_heap.i.i1390
  %hp_i.i.i1394 = ptrtoint ptr %hp.i.i1391 to i64
  %htagged.i.i1395 = or disjoint i64 %hp_i.i.i1394, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1391, ptr nonnull align 8 %buf.i1384, i64 %len.i1386, i1 false)
  %pref32.i.i1396 = load i32, ptr %hp.i.i1391, align 16
  %pref64.i.i1397 = zext i32 %pref32.i.i1396 to i64
  %pref_sh.i.i1398 = shl nuw i64 %pref64.i.i1397, 32
  %w0_out.i.i1399 = or disjoint i64 %pref_sh.i.i1398, %len.i1386
  %ls0.i.i1400 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1399, 0
  %ls1.i.i1401 = insertvalue %ArchxStr %ls0.i.i1400, i64 %htagged.i.i1395, 1
  br label %archx_str_from_int.exit1411

archx_str_from_int.exit1411:                      ; preds = %archx_str_concat.exit519, %pack_sso.i.i1404, %copy_long.i.i1393
  %common.ret.op.i.i1402 = phi %ArchxStr [ %ss1.i.i1410, %pack_sso.i.i1404 ], [ %ls1.i.i1401, %copy_long.i.i1393 ], [ zeroinitializer, %archx_str_concat.exit519 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1383)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1384)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i520)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i521)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i522)
  %aw0.i523 = extractvalue %ArchxStr %common.ret.op.i502, 0
  %aw1.i524 = extractvalue %ArchxStr %common.ret.op.i502, 1
  %bw0.i525 = extractvalue %ArchxStr %common.ret.op.i.i1402, 0
  %bw1.i526 = extractvalue %ArchxStr %common.ret.op.i.i1402, 1
  %alen.i527 = and i64 %aw0.i523, 4294967295
  %blen.i528 = and i64 %bw0.i525, 4294967295
  %az.i529 = icmp eq i64 %alen.i527, 0
  br i1 %az.i529, label %ret_b_clone.i583, label %chk_bz.i530

ret_b_clone.i583:                                 ; preds = %archx_str_from_int.exit1411
  %long.i1414 = icmp ult i64 %blen.i528, 13
  %tag.i1418 = and i64 %bw1.i526, 3
  %owned.not.i1419 = icmp eq i64 %tag.i1418, 0
  %or.cond2060 = select i1 %long.i1414, i1 true, i1 %owned.not.i1419
  br i1 %or.cond2060, label %archx_str_concat.exit585, label %dup_heap.i1420

dup_heap.i1420:                                   ; preds = %ret_b_clone.i583
  %dst.i1421 = tail call noalias align 16 ptr @malloc(i64 %blen.i528)
  %isnull.i1422 = icmp eq ptr %dst.i1421, null
  br i1 %isnull.i1422, label %oom.i1429, label %copy.i1423

oom.i1429:                                        ; preds = %dup_heap.i1420
  tail call fastcc void @archx_oom_fail()
  unreachable

copy.i1423:                                       ; preds = %dup_heap.i1420
  %src_i.i1424 = and i64 %bw1.i526, -4
  %src.i1425 = inttoptr i64 %src_i.i1424 to ptr
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1421, ptr nonnull align 4 %src.i1425, i64 %blen.i528, i1 false)
  %dst_i.i1426 = ptrtoint ptr %dst.i1421 to i64
  %tagged.i1427 = or disjoint i64 %dst_i.i1426, 1
  %out.i1428 = insertvalue %ArchxStr %common.ret.op.i.i1402, i64 %tagged.i1427, 1
  br label %archx_str_concat.exit585

chk_bz.i530:                                      ; preds = %archx_str_from_int.exit1411
  %bz.i531 = icmp eq i64 %blen.i528, 0
  br i1 %bz.i531, label %ret_a_clone.i581, label %calc_tot.i532

ret_a_clone.i581:                                 ; preds = %chk_bz.i530
  %long.i1433 = icmp ult i64 %alen.i527, 13
  %tag.i1437 = and i64 %aw1.i524, 3
  %owned.not.i1438 = icmp eq i64 %tag.i1437, 0
  %or.cond2061 = select i1 %long.i1433, i1 true, i1 %owned.not.i1438
  br i1 %or.cond2061, label %archx_str_concat.exit585, label %dup_heap.i1439

dup_heap.i1439:                                   ; preds = %ret_a_clone.i581
  %dst.i1440 = tail call noalias align 16 ptr @malloc(i64 %alen.i527)
  %isnull.i1441 = icmp eq ptr %dst.i1440, null
  br i1 %isnull.i1441, label %oom.i1448, label %copy.i1442

oom.i1448:                                        ; preds = %dup_heap.i1439
  tail call fastcc void @archx_oom_fail()
  unreachable

copy.i1442:                                       ; preds = %dup_heap.i1439
  %src_i.i1443 = and i64 %aw1.i524, -4
  %src.i1444 = inttoptr i64 %src_i.i1443 to ptr
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1440, ptr nonnull align 4 %src.i1444, i64 %alen.i527, i1 false)
  %dst_i.i1445 = ptrtoint ptr %dst.i1440 to i64
  %tagged.i1446 = or disjoint i64 %dst_i.i1445, 1
  %out.i1447 = insertvalue %ArchxStr %common.ret.op.i502, i64 %tagged.i1446, 1
  br label %archx_str_concat.exit585

calc_tot.i532:                                    ; preds = %chk_bz.i530
  %tot.i533 = add nuw nsw i64 %blen.i528, %alen.i527
  %too_big.i534 = icmp ugt i64 %tot.i533, 2147483647
  br i1 %too_big.i534, label %oom.i563, label %mat_a.i535

oom.i563:                                         ; preds = %alloc_heap.i549, %calc_tot.i532
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i535:                                       ; preds = %calc_tot.i532
  %ashort.i536 = icmp ult i64 %alen.i527, 13
  br i1 %ashort.i536, label %mat_a_short.i577, label %mat_a_long.i537

mat_a_short.i577:                                 ; preds = %mat_a.i535
  %ap4.i578 = lshr i64 %aw0.i523, 32
  %ap4_32.i579 = trunc i64 %ap4.i578 to i32
  store i32 %ap4_32.i579, ptr %atmp.i520, align 4
  %atmp4.i580 = getelementptr inbounds i8, ptr %atmp.i520, i64 4
  store i64 %aw1.i524, ptr %atmp4.i580, align 4
  br label %mat_b.i540

mat_a_long.i537:                                  ; preds = %mat_a.i535
  %araw.i538 = and i64 %aw1.i524, -4
  %alptr.i539 = inttoptr i64 %araw.i538 to ptr
  br label %mat_b.i540

mat_b.i540:                                       ; preds = %mat_a_long.i537, %mat_a_short.i577
  %aptr.i541 = phi ptr [ %atmp.i520, %mat_a_short.i577 ], [ %alptr.i539, %mat_a_long.i537 ]
  %bshort.i542 = icmp ult i64 %blen.i528, 13
  br i1 %bshort.i542, label %mat_b_short.i573, label %mat_b_long.i543

mat_b_short.i573:                                 ; preds = %mat_b.i540
  %bp4.i574 = lshr i64 %bw0.i525, 32
  %bp4_32.i575 = trunc i64 %bp4.i574 to i32
  store i32 %bp4_32.i575, ptr %btmp.i521, align 4
  %btmp4.i576 = getelementptr inbounds i8, ptr %btmp.i521, i64 4
  store i64 %bw1.i526, ptr %btmp4.i576, align 4
  br label %build.i546

mat_b_long.i543:                                  ; preds = %mat_b.i540
  %braw.i544 = and i64 %bw1.i526, -4
  %blptr.i545 = inttoptr i64 %braw.i544 to ptr
  br label %build.i546

build.i546:                                       ; preds = %mat_b_long.i543, %mat_b_short.i573
  %bptr.i547 = phi ptr [ %btmp.i521, %mat_b_short.i573 ], [ %blptr.i545, %mat_b_long.i543 ]
  %fits_sso.i548 = icmp ult i64 %tot.i533, 13
  br i1 %fits_sso.i548, label %build_sso.i564, label %alloc_heap.i549

build_sso.i564:                                   ; preds = %build.i546
  %out_sso8.i565 = getelementptr inbounds i8, ptr %out_sso.i522, i64 8
  %tot32.i566 = trunc i64 %tot.i533 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i522, i8 0, i64 16, i1 false)
  store i32 %tot32.i566, ptr %out_sso.i522, align 8
  %sso_dst_a.i567 = getelementptr inbounds i8, ptr %out_sso.i522, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i567, ptr nonnull align 1 %aptr.i541, i64 %alen.i527, i1 false)
  %sso_dst_b.i568 = getelementptr inbounds i8, ptr %sso_dst_a.i567, i64 %alen.i527
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i568, ptr nonnull align 1 %bptr.i547, i64 %blen.i528, i1 false)
  %rw0.i569 = load i64, ptr %out_sso.i522, align 8
  %rw1.i570 = load i64, ptr %out_sso8.i565, align 8
  %rs0.i571 = insertvalue %ArchxStr poison, i64 %rw0.i569, 0
  %rs1.i572 = insertvalue %ArchxStr %rs0.i571, i64 %rw1.i570, 1
  br label %archx_str_concat.exit585

alloc_heap.i549:                                  ; preds = %build.i546
  %hp.i550 = tail call noalias align 16 ptr @malloc(i64 %tot.i533)
  %hnull.i551 = icmp eq ptr %hp.i550, null
  br i1 %hnull.i551, label %oom.i563, label %copy_long.i552

copy_long.i552:                                   ; preds = %alloc_heap.i549
  %hp_i.i553 = ptrtoint ptr %hp.i550 to i64
  %htagged.i554 = or disjoint i64 %hp_i.i553, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i550, ptr nonnull align 1 %aptr.i541, i64 %alen.i527, i1 false)
  %dst_b.i555 = getelementptr inbounds i8, ptr %hp.i550, i64 %alen.i527
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i555, ptr nonnull align 1 %bptr.i547, i64 %blen.i528, i1 false)
  %pref32.i556 = load i32, ptr %hp.i550, align 16
  %pref64.i557 = zext i32 %pref32.i556 to i64
  %pref_sh.i558 = shl nuw i64 %pref64.i557, 32
  %w0_out.i559 = or disjoint i64 %pref_sh.i558, %tot.i533
  %ls0.i560 = insertvalue %ArchxStr poison, i64 %w0_out.i559, 0
  %ls1.i561 = insertvalue %ArchxStr %ls0.i560, i64 %htagged.i554, 1
  br label %archx_str_concat.exit585

archx_str_concat.exit585:                         ; preds = %copy.i1442, %ret_a_clone.i581, %copy.i1423, %ret_b_clone.i583, %build_sso.i564, %copy_long.i552
  %common.ret.op.i562 = phi %ArchxStr [ %rs1.i572, %build_sso.i564 ], [ %ls1.i561, %copy_long.i552 ], [ %out.i1428, %copy.i1423 ], [ %common.ret.op.i.i1402, %ret_b_clone.i583 ], [ %out.i1447, %copy.i1442 ], [ %common.ret.op.i502, %ret_a_clone.i581 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i520)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i521)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i522)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i)
  %w0.i1450 = extractvalue %ArchxStr %common.ret.op.i562, 0
  %w1.i1451 = extractvalue %ArchxStr %common.ret.op.i562, 1
  %len.i1452 = and i64 %w0.i1450, 4294967295
  %short.i = icmp ult i64 %len.i1452, 13
  br i1 %short.i, label %emit.i, label %emit.thread.i

emit.thread.i:                                    ; preds = %archx_str_concat.exit585
  %raw.i1453 = and i64 %w1.i1451, -4
  %lptr.i = inttoptr i64 %raw.i1453 to ptr
  br label %chk_nul.i

emit.i:                                           ; preds = %archx_str_concat.exit585
  %p4.i = lshr i64 %w0.i1450, 32
  %p4_32.i = trunc i64 %p4.i to i32
  store i32 %p4_32.i, ptr %tmp.i, align 4
  %tmp4.i = getelementptr inbounds i8, ptr %tmp.i, i64 4
  store i64 %w1.i1451, ptr %tmp4.i, align 4
  %pos.not.i = icmp eq i64 %len.i1452, 0
  br i1 %pos.not.i, label %do_nl.i, label %chk_nul.i

chk_nul.i:                                        ; preds = %emit.i, %emit.thread.i
  %data3.i = phi ptr [ %lptr.i, %emit.thread.i ], [ %tmp.i, %emit.i ]
  %nul.i = call ptr @memchr(ptr nonnull %data3.i, i32 0, i64 %len.i1452)
  %has_nul.not.i = icmp eq ptr %nul.i, null
  br i1 %has_nul.not.i, label %fast_printf.i, label %byte_loop.i

fast_printf.i:                                    ; preds = %chk_nul.i
  %len32.i = trunc i64 %w0.i1450 to i32
  %np.i = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i, ptr nonnull %data3.i)
  br label %archx_str_print.exit

byte_loop.i:                                      ; preds = %chk_nul.i, %byte_loop.i
  %bi.i = phi i64 [ %bnext.i, %byte_loop.i ], [ 0, %chk_nul.i ]
  %bp.i = getelementptr inbounds i8, ptr %data3.i, i64 %bi.i
  %ch8.i = load i8, ptr %bp.i, align 1
  %ch32.i = zext i8 %ch8.i to i32
  %pc.i = tail call i32 @putchar(i32 %ch32.i)
  %bnext.i = add nuw nsw i64 %bi.i, 1
  %exitcond.not.i = icmp eq i64 %bnext.i, %len.i1452
  br i1 %exitcond.not.i, label %do_nl.i, label %byte_loop.i

do_nl.i:                                          ; preds = %byte_loop.i, %emit.i
  %nc.i = tail call i32 @putchar(i32 10)
  br label %archx_str_print.exit

archx_str_print.exit:                             ; preds = %fast_printf.i, %do_nl.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i)
  %tag.i = and i64 %w1.i1451, 1
  %owned.not.i = icmp eq i64 %tag.i, 0
  %or.cond2062 = select i1 %short.i, i1 true, i1 %owned.not.i
  br i1 %or.cond2062, label %archx_str_drop.exit, label %do_free.i

do_free.i:                                        ; preds = %archx_str_print.exit
  %raw.i = and i64 %w1.i1451, -2
  %ptr.i = inttoptr i64 %raw.i to ptr
  call void @free(ptr %ptr.i)
  br label %archx_str_drop.exit

archx_str_drop.exit:                              ; preds = %archx_str_print.exit, %do_free.i
  %long.i69 = icmp ult i64 %blen.i528, 13
  %tag.i72 = and i64 %bw1.i526, 1
  %owned.not.i73 = icmp eq i64 %tag.i72, 0
  %or.cond2063 = select i1 %long.i69, i1 true, i1 %owned.not.i73
  br i1 %or.cond2063, label %archx_str_drop.exit77, label %do_free.i74

do_free.i74:                                      ; preds = %archx_str_drop.exit
  %raw.i75 = and i64 %bw1.i526, -2
  %ptr.i76 = inttoptr i64 %raw.i75 to ptr
  call void @free(ptr %ptr.i76)
  br label %archx_str_drop.exit77

archx_str_drop.exit77:                            ; preds = %archx_str_drop.exit, %do_free.i74
  %long.i80 = icmp ult i64 %alen.i527, 13
  %tag.i83 = and i64 %aw1.i524, 1
  %owned.not.i84 = icmp eq i64 %tag.i83, 0
  %or.cond2064 = select i1 %long.i80, i1 true, i1 %owned.not.i84
  br i1 %or.cond2064, label %archx_str_drop.exit88, label %do_free.i85

do_free.i85:                                      ; preds = %archx_str_drop.exit77
  %raw.i86 = and i64 %aw1.i524, -2
  %ptr.i87 = inttoptr i64 %raw.i86 to ptr
  call void @free(ptr %ptr.i87)
  br label %archx_str_drop.exit88

archx_str_drop.exit88:                            ; preds = %archx_str_drop.exit77, %do_free.i85
  %long.i91 = icmp ult i64 %alen.i471, 13
  %tag.i94 = and i64 %aw1.i470, 1
  %owned.not.i95 = icmp eq i64 %tag.i94, 0
  %or.cond2065 = select i1 %long.i91, i1 true, i1 %owned.not.i95
  br i1 %or.cond2065, label %archx_str_drop.exit99, label %do_free.i96

do_free.i96:                                      ; preds = %archx_str_drop.exit88
  %raw.i97 = and i64 %aw1.i470, -2
  %ptr.i98 = inttoptr i64 %raw.i97 to ptr
  call void @free(ptr %ptr.i98)
  br label %archx_str_drop.exit99

archx_str_drop.exit99:                            ; preds = %archx_str_drop.exit88, %do_free.i96
  %long.i102 = icmp ult i64 %blen.i408, 13
  %tag.i105 = and i64 %bw1.i406, 1
  %owned.not.i106 = icmp eq i64 %tag.i105, 0
  %or.cond2066 = select i1 %long.i102, i1 true, i1 %owned.not.i106
  br i1 %or.cond2066, label %archx_str_drop.exit110, label %do_free.i107

do_free.i107:                                     ; preds = %archx_str_drop.exit99
  %raw.i108 = and i64 %bw1.i406, -2
  %ptr.i109 = inttoptr i64 %raw.i108 to ptr
  call void @free(ptr %ptr.i109)
  br label %archx_str_drop.exit110

archx_str_drop.exit110:                           ; preds = %archx_str_drop.exit99, %do_free.i107
  %long.i113 = icmp ult i64 %alen.i407, 13
  %tag.i116 = and i64 %aw1.i404, 1
  %owned.not.i117 = icmp eq i64 %tag.i116, 0
  %or.cond2067 = select i1 %long.i113, i1 true, i1 %owned.not.i117
  br i1 %or.cond2067, label %archx_str_drop.exit121, label %do_free.i118

do_free.i118:                                     ; preds = %archx_str_drop.exit110
  %raw.i119 = and i64 %aw1.i404, -2
  %ptr.i120 = inttoptr i64 %raw.i119 to ptr
  call void @free(ptr %ptr.i120)
  br label %archx_str_drop.exit121

archx_str_drop.exit121:                           ; preds = %archx_str_drop.exit110, %do_free.i118
  %long.i124 = icmp ult i64 %alen.i, 13
  %tag.i127 = and i64 %aw1.i, 1
  %owned.not.i128 = icmp eq i64 %tag.i127, 0
  %or.cond2068 = select i1 %long.i124, i1 true, i1 %owned.not.i128
  br i1 %or.cond2068, label %archx_str_drop.exit132, label %do_free.i129

do_free.i129:                                     ; preds = %archx_str_drop.exit121
  %raw.i130 = and i64 %aw1.i, -2
  %ptr.i131 = inttoptr i64 %raw.i130 to ptr
  call void @free(ptr %ptr.i131)
  br label %archx_str_drop.exit132

archx_str_drop.exit132:                           ; preds = %archx_str_drop.exit121, %do_free.i129
  %long.i135 = icmp ult i64 %blen.i, 13
  %tag.i138 = and i64 %bw1.i, 1
  %owned.not.i139 = icmp eq i64 %tag.i138, 0
  %or.cond2069 = select i1 %long.i135, i1 true, i1 %owned.not.i139
  br i1 %or.cond2069, label %archx_str_drop.exit143, label %do_free.i140

do_free.i140:                                     ; preds = %archx_str_drop.exit132
  %raw.i141 = and i64 %bw1.i, -2
  %ptr.i142 = inttoptr i64 %raw.i141 to ptr
  call void @free(ptr %ptr.i142)
  br label %archx_str_drop.exit143

archx_str_drop.exit143:                           ; preds = %archx_str_drop.exit132, %do_free.i140
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1455)
  %n32.i1456 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1455, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 99)
  %len.i1457 = sext i32 %n32.i1456 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1454)
  %z.i.i1458 = icmp slt i32 %n32.i1456, 1
  br i1 %z.i.i1458, label %archx_str_from_int.exit1482, label %chk_sso.i.i1459

oom.i.i1474:                                      ; preds = %alloc_heap.i.i1461
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1459:                                  ; preds = %archx_str_drop.exit143
  %short.i.i1460 = icmp ult i32 %n32.i1456, 13
  br i1 %short.i.i1460, label %pack_sso.i.i1475, label %alloc_heap.i.i1461

pack_sso.i.i1475:                                 ; preds = %chk_sso.i.i1459
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1454, i8 0, i64 16, i1 false)
  store i32 %n32.i1456, ptr %sso.i.i1454, align 8
  %sso.i.i1454.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1454, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1454.4.sroa_idx, ptr nonnull align 8 %buf.i1455, i64 %len.i1457, i1 false)
  %sso.i.i1454.0.sso.i.i1454.0.sso.i.i1454.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1477 = load i64, ptr %sso.i.i1454, align 8
  %sso.i.i1454.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1454, i64 8
  %sso.i.i1454.8.sso.i.i1454.8.sso.i.i1454.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1479 = load i64, ptr %sso.i.i1454.8.sroa_idx, align 8
  %ss0.i.i1480 = insertvalue %ArchxStr poison, i64 %sso.i.i1454.0.sso.i.i1454.0.sso.i.i1454.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1477, 0
  %ss1.i.i1481 = insertvalue %ArchxStr %ss0.i.i1480, i64 %sso.i.i1454.8.sso.i.i1454.8.sso.i.i1454.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1479, 1
  br label %archx_str_from_int.exit1482

alloc_heap.i.i1461:                               ; preds = %chk_sso.i.i1459
  %hp.i.i1462 = call noalias align 16 ptr @malloc(i64 %len.i1457)
  %hnull.i.i1463 = icmp eq ptr %hp.i.i1462, null
  br i1 %hnull.i.i1463, label %oom.i.i1474, label %copy_long.i.i1464

copy_long.i.i1464:                                ; preds = %alloc_heap.i.i1461
  %hp_i.i.i1465 = ptrtoint ptr %hp.i.i1462 to i64
  %htagged.i.i1466 = or disjoint i64 %hp_i.i.i1465, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1462, ptr nonnull align 8 %buf.i1455, i64 %len.i1457, i1 false)
  %pref32.i.i1467 = load i32, ptr %hp.i.i1462, align 16
  %pref64.i.i1468 = zext i32 %pref32.i.i1467 to i64
  %pref_sh.i.i1469 = shl nuw i64 %pref64.i.i1468, 32
  %w0_out.i.i1470 = or disjoint i64 %pref_sh.i.i1469, %len.i1457
  %ls0.i.i1471 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1470, 0
  %ls1.i.i1472 = insertvalue %ArchxStr %ls0.i.i1471, i64 %htagged.i.i1466, 1
  br label %archx_str_from_int.exit1482

archx_str_from_int.exit1482:                      ; preds = %archx_str_drop.exit143, %pack_sso.i.i1475, %copy_long.i.i1464
  %common.ret.op.i.i1473 = phi %ArchxStr [ %ss1.i.i1481, %pack_sso.i.i1475 ], [ %ls1.i.i1472, %copy_long.i.i1464 ], [ zeroinitializer, %archx_str_drop.exit143 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1454)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1455)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i587)
  %bw0.i589 = extractvalue %ArchxStr %common.ret.op.i.i1473, 0
  %bw1.i590 = extractvalue %ArchxStr %common.ret.op.i.i1473, 1
  %blen.i591 = and i64 %bw0.i589, 4294967295
  %bz.i593 = icmp eq i64 %blen.i591, 0
  br i1 %bz.i593, label %archx_str_concat.exit639, label %calc_tot.i594

calc_tot.i594:                                    ; preds = %archx_str_from_int.exit1482
  %tot.i595 = add nuw nsw i64 %blen.i591, 5
  %too_big.i596 = icmp ugt i64 %blen.i591, 2147483642
  br i1 %too_big.i596, label %oom.i623, label %mat_a.i597

oom.i623:                                         ; preds = %alloc_heap.i609, %calc_tot.i594
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i597:                                       ; preds = %calc_tot.i594
  %bshort.i602 = icmp ult i64 %blen.i591, 13
  br i1 %bshort.i602, label %build.i606, label %build.i606.thread

build.i606.thread:                                ; preds = %mat_a.i597
  %braw.i604 = and i64 %bw1.i590, -4
  %blptr.i605 = inttoptr i64 %braw.i604 to ptr
  br label %alloc_heap.i609

build.i606:                                       ; preds = %mat_a.i597
  %bp4.i634 = lshr i64 %bw0.i589, 32
  %bp4_32.i635 = trunc i64 %bp4.i634 to i32
  store i32 %bp4_32.i635, ptr %btmp.i587, align 4
  %btmp4.i636 = getelementptr inbounds i8, ptr %btmp.i587, i64 4
  store i64 %bw1.i590, ptr %btmp4.i636, align 4
  %fits_sso.i608 = icmp ult i64 %blen.i591, 8
  br i1 %fits_sso.i608, label %build_sso.i624, label %alloc_heap.i609

build_sso.i624:                                   ; preds = %build.i606
  store i56 0, ptr %out_sso.i588.sroa.6.sroa.5.sroa.0, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i588.sroa.6.sroa.5.sroa.0, ptr nonnull align 4 %btmp.i587, i64 %blen.i591, i1 false)
  %out_sso.i588.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i595, 8097884940793806848
  %out_sso.i588.sroa.6.sroa.5.sroa.0.0.out_sso.i588.sroa.6.sroa.5.sroa.0.0.out_sso.i588.sroa.6.sroa.5.sroa.0.0.out_sso.i588.sroa.6.sroa.5.sroa.0.0.out_sso.i588.sroa.6.sroa.5.0.out_sso.i588.sroa.6.8.rw1.i630 = load i56, ptr %out_sso.i588.sroa.6.sroa.5.sroa.0, align 8
  %out_sso.i588.sroa.6.sroa.5.0.insert.ext = zext i56 %out_sso.i588.sroa.6.sroa.5.sroa.0.0.out_sso.i588.sroa.6.sroa.5.sroa.0.0.out_sso.i588.sroa.6.sroa.5.sroa.0.0.out_sso.i588.sroa.6.sroa.5.sroa.0.0.out_sso.i588.sroa.6.sroa.5.0.out_sso.i588.sroa.6.8.rw1.i630 to i64
  %out_sso.i588.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i588.sroa.6.sroa.5.0.insert.ext, 8
  %out_sso.i588.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i588.sroa.6.sroa.5.0.insert.shift, 61
  %rs0.i631 = insertvalue %ArchxStr poison, i64 %out_sso.i588.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i632 = insertvalue %ArchxStr %rs0.i631, i64 %out_sso.i588.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit639

alloc_heap.i609:                                  ; preds = %build.i606.thread, %build.i606
  %bptr.i6072225 = phi ptr [ %blptr.i605, %build.i606.thread ], [ %btmp.i587, %build.i606 ]
  %hp.i610 = call noalias align 16 ptr @malloc(i64 %tot.i595)
  %hnull.i611 = icmp eq ptr %hp.i610, null
  br i1 %hnull.i611, label %oom.i623, label %copy_long.i612

copy_long.i612:                                   ; preds = %alloc_heap.i609
  %hp_i.i613 = ptrtoint ptr %hp.i610 to i64
  %htagged.i614 = or disjoint i64 %hp_i.i613, 1
  store i32 1885435763, ptr %hp.i610, align 16
  %atmp.i586.sroa.5.0.hp.i610.sroa_idx = getelementptr inbounds i8, ptr %hp.i610, i64 4
  store i8 61, ptr %atmp.i586.sroa.5.0.hp.i610.sroa_idx, align 4
  %dst_b.i615 = getelementptr inbounds i8, ptr %hp.i610, i64 5
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i615, ptr nonnull align 1 %bptr.i6072225, i64 %blen.i591, i1 false)
  %w0_out.i619 = or disjoint i64 %tot.i595, 8097884940793806848
  %ls0.i620 = insertvalue %ArchxStr poison, i64 %w0_out.i619, 0
  %ls1.i621 = insertvalue %ArchxStr %ls0.i620, i64 %htagged.i614, 1
  br label %archx_str_concat.exit639

archx_str_concat.exit639:                         ; preds = %archx_str_from_int.exit1482, %build_sso.i624, %copy_long.i612
  %common.ret.op.i622 = phi %ArchxStr [ %rs1.i632, %build_sso.i624 ], [ %ls1.i621, %copy_long.i612 ], [ { i64 8097884940793806853, i64 61 }, %archx_str_from_int.exit1482 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i587)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i640)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i642)
  %aw0.i643 = extractvalue %ArchxStr %common.ret.op.i622, 0
  %aw1.i644 = extractvalue %ArchxStr %common.ret.op.i622, 1
  %alen.i645 = and i64 %aw0.i643, 4294967295
  %az.i646 = icmp eq i64 %alen.i645, 0
  br i1 %az.i646, label %archx_str_concat.exit693, label %chk_bz.i647

chk_bz.i647:                                      ; preds = %archx_str_concat.exit639
  %tot.i649 = add nuw nsw i64 %alen.i645, 1
  %too_big.i650 = icmp ugt i64 %alen.i645, 2147483646
  br i1 %too_big.i650, label %oom.i677, label %mat_a.i651

oom.i677:                                         ; preds = %alloc_heap.i663, %chk_bz.i647
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i651:                                       ; preds = %chk_bz.i647
  %ashort.i652 = icmp ult i64 %alen.i645, 13
  br i1 %ashort.i652, label %mat_b.i656, label %mat_b.i656.thread

mat_b.i656.thread:                                ; preds = %mat_a.i651
  %araw.i654 = and i64 %aw1.i644, -4
  %alptr.i655 = inttoptr i64 %araw.i654 to ptr
  br label %alloc_heap.i663

mat_b.i656:                                       ; preds = %mat_a.i651
  %ap4.i688 = lshr i64 %aw0.i643, 32
  %ap4_32.i689 = trunc i64 %ap4.i688 to i32
  store i32 %ap4_32.i689, ptr %atmp.i640, align 4
  %atmp4.i690 = getelementptr inbounds i8, ptr %atmp.i640, i64 4
  store i64 %aw1.i644, ptr %atmp4.i690, align 4
  %fits_sso.i662.not = icmp eq i64 %alen.i645, 12
  br i1 %fits_sso.i662.not, label %alloc_heap.i663, label %build_sso.i678

build_sso.i678:                                   ; preds = %mat_b.i656
  %out_sso8.i679 = getelementptr inbounds i8, ptr %out_sso.i642, i64 8
  %tot32.i680 = trunc i64 %tot.i649 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i642, i8 0, i64 16, i1 false)
  store i32 %tot32.i680, ptr %out_sso.i642, align 8
  %sso_dst_a.i681 = getelementptr inbounds i8, ptr %out_sso.i642, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i681, ptr nonnull align 4 %atmp.i640, i64 %alen.i645, i1 false)
  %sso_dst_b.i682 = getelementptr inbounds i8, ptr %sso_dst_a.i681, i64 %alen.i645
  store i8 44, ptr %sso_dst_b.i682, align 1
  %rw0.i683 = load i64, ptr %out_sso.i642, align 8
  %rw1.i684 = load i64, ptr %out_sso8.i679, align 8
  %rs0.i685 = insertvalue %ArchxStr poison, i64 %rw0.i683, 0
  %rs1.i686 = insertvalue %ArchxStr %rs0.i685, i64 %rw1.i684, 1
  br label %archx_str_concat.exit693

alloc_heap.i663:                                  ; preds = %mat_b.i656.thread, %mat_b.i656
  %aptr.i6571984 = phi ptr [ %alptr.i655, %mat_b.i656.thread ], [ %atmp.i640, %mat_b.i656 ]
  %hp.i664 = call noalias align 16 ptr @malloc(i64 %tot.i649)
  %hnull.i665 = icmp eq ptr %hp.i664, null
  br i1 %hnull.i665, label %oom.i677, label %copy_long.i666

copy_long.i666:                                   ; preds = %alloc_heap.i663
  %hp_i.i667 = ptrtoint ptr %hp.i664 to i64
  %htagged.i668 = or disjoint i64 %hp_i.i667, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i664, ptr nonnull align 1 %aptr.i6571984, i64 %alen.i645, i1 false)
  %dst_b.i669 = getelementptr inbounds i8, ptr %hp.i664, i64 %alen.i645
  store i8 44, ptr %dst_b.i669, align 1
  %pref32.i670 = load i32, ptr %hp.i664, align 16
  %pref64.i671 = zext i32 %pref32.i670 to i64
  %pref_sh.i672 = shl nuw i64 %pref64.i671, 32
  %w0_out.i673 = or disjoint i64 %pref_sh.i672, %tot.i649
  %ls0.i674 = insertvalue %ArchxStr poison, i64 %w0_out.i673, 0
  %ls1.i675 = insertvalue %ArchxStr %ls0.i674, i64 %htagged.i668, 1
  br label %archx_str_concat.exit693

archx_str_concat.exit693:                         ; preds = %archx_str_concat.exit639, %build_sso.i678, %copy_long.i666
  %common.ret.op.i676 = phi %ArchxStr [ %rs1.i686, %build_sso.i678 ], [ %ls1.i675, %copy_long.i666 ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit639 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i640)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i642)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1486)
  %n32.i1487 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1486, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 10)
  %len.i1488 = sext i32 %n32.i1487 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1485)
  %z.i.i1489 = icmp slt i32 %n32.i1487, 1
  br i1 %z.i.i1489, label %archx_str_from_int.exit1513, label %chk_sso.i.i1490

oom.i.i1505:                                      ; preds = %alloc_heap.i.i1492
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1490:                                  ; preds = %archx_str_concat.exit693
  %short.i.i1491 = icmp ult i32 %n32.i1487, 13
  br i1 %short.i.i1491, label %pack_sso.i.i1506, label %alloc_heap.i.i1492

pack_sso.i.i1506:                                 ; preds = %chk_sso.i.i1490
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1485, i8 0, i64 16, i1 false)
  store i32 %n32.i1487, ptr %sso.i.i1485, align 8
  %sso.i.i1485.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1485, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1485.4.sroa_idx, ptr nonnull align 8 %buf.i1486, i64 %len.i1488, i1 false)
  %sso.i.i1485.0.sso.i.i1485.0.sso.i.i1485.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1508 = load i64, ptr %sso.i.i1485, align 8
  %sso.i.i1485.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1485, i64 8
  %sso.i.i1485.8.sso.i.i1485.8.sso.i.i1485.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1510 = load i64, ptr %sso.i.i1485.8.sroa_idx, align 8
  %ss0.i.i1511 = insertvalue %ArchxStr poison, i64 %sso.i.i1485.0.sso.i.i1485.0.sso.i.i1485.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1508, 0
  %ss1.i.i1512 = insertvalue %ArchxStr %ss0.i.i1511, i64 %sso.i.i1485.8.sso.i.i1485.8.sso.i.i1485.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1510, 1
  br label %archx_str_from_int.exit1513

alloc_heap.i.i1492:                               ; preds = %chk_sso.i.i1490
  %hp.i.i1493 = call noalias align 16 ptr @malloc(i64 %len.i1488)
  %hnull.i.i1494 = icmp eq ptr %hp.i.i1493, null
  br i1 %hnull.i.i1494, label %oom.i.i1505, label %copy_long.i.i1495

copy_long.i.i1495:                                ; preds = %alloc_heap.i.i1492
  %hp_i.i.i1496 = ptrtoint ptr %hp.i.i1493 to i64
  %htagged.i.i1497 = or disjoint i64 %hp_i.i.i1496, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1493, ptr nonnull align 8 %buf.i1486, i64 %len.i1488, i1 false)
  %pref32.i.i1498 = load i32, ptr %hp.i.i1493, align 16
  %pref64.i.i1499 = zext i32 %pref32.i.i1498 to i64
  %pref_sh.i.i1500 = shl nuw i64 %pref64.i.i1499, 32
  %w0_out.i.i1501 = or disjoint i64 %pref_sh.i.i1500, %len.i1488
  %ls0.i.i1502 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1501, 0
  %ls1.i.i1503 = insertvalue %ArchxStr %ls0.i.i1502, i64 %htagged.i.i1497, 1
  br label %archx_str_from_int.exit1513

archx_str_from_int.exit1513:                      ; preds = %archx_str_concat.exit693, %pack_sso.i.i1506, %copy_long.i.i1495
  %common.ret.op.i.i1504 = phi %ArchxStr [ %ss1.i.i1512, %pack_sso.i.i1506 ], [ %ls1.i.i1503, %copy_long.i.i1495 ], [ zeroinitializer, %archx_str_concat.exit693 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1485)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1486)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i694)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i695)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i696)
  %aw0.i697 = extractvalue %ArchxStr %common.ret.op.i676, 0
  %aw1.i698 = extractvalue %ArchxStr %common.ret.op.i676, 1
  %bw0.i699 = extractvalue %ArchxStr %common.ret.op.i.i1504, 0
  %bw1.i700 = extractvalue %ArchxStr %common.ret.op.i.i1504, 1
  %alen.i701 = and i64 %aw0.i697, 4294967295
  %blen.i702 = and i64 %bw0.i699, 4294967295
  %az.i703 = icmp eq i64 %alen.i701, 0
  br i1 %az.i703, label %ret_b_clone.i757, label %chk_bz.i704

ret_b_clone.i757:                                 ; preds = %archx_str_from_int.exit1513
  %long.i1516 = icmp ult i64 %blen.i702, 13
  %tag.i1520 = and i64 %bw1.i700, 3
  %owned.not.i1521 = icmp eq i64 %tag.i1520, 0
  %or.cond2070 = select i1 %long.i1516, i1 true, i1 %owned.not.i1521
  br i1 %or.cond2070, label %archx_str_concat.exit759, label %dup_heap.i1522

dup_heap.i1522:                                   ; preds = %ret_b_clone.i757
  %dst.i1523 = call noalias align 16 ptr @malloc(i64 %blen.i702)
  %isnull.i1524 = icmp eq ptr %dst.i1523, null
  br i1 %isnull.i1524, label %oom.i1531, label %copy.i1525

oom.i1531:                                        ; preds = %dup_heap.i1522
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1525:                                       ; preds = %dup_heap.i1522
  %src_i.i1526 = and i64 %bw1.i700, -4
  %src.i1527 = inttoptr i64 %src_i.i1526 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1523, ptr nonnull align 4 %src.i1527, i64 %blen.i702, i1 false)
  %dst_i.i1528 = ptrtoint ptr %dst.i1523 to i64
  %tagged.i1529 = or disjoint i64 %dst_i.i1528, 1
  %out.i1530 = insertvalue %ArchxStr %common.ret.op.i.i1504, i64 %tagged.i1529, 1
  br label %archx_str_concat.exit759

chk_bz.i704:                                      ; preds = %archx_str_from_int.exit1513
  %bz.i705 = icmp eq i64 %blen.i702, 0
  br i1 %bz.i705, label %ret_a_clone.i755, label %calc_tot.i706

ret_a_clone.i755:                                 ; preds = %chk_bz.i704
  %long.i1535 = icmp ult i64 %alen.i701, 13
  %tag.i1539 = and i64 %aw1.i698, 3
  %owned.not.i1540 = icmp eq i64 %tag.i1539, 0
  %or.cond2071 = select i1 %long.i1535, i1 true, i1 %owned.not.i1540
  br i1 %or.cond2071, label %archx_str_concat.exit759, label %dup_heap.i1541

dup_heap.i1541:                                   ; preds = %ret_a_clone.i755
  %dst.i1542 = call noalias align 16 ptr @malloc(i64 %alen.i701)
  %isnull.i1543 = icmp eq ptr %dst.i1542, null
  br i1 %isnull.i1543, label %oom.i1550, label %copy.i1544

oom.i1550:                                        ; preds = %dup_heap.i1541
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1544:                                       ; preds = %dup_heap.i1541
  %src_i.i1545 = and i64 %aw1.i698, -4
  %src.i1546 = inttoptr i64 %src_i.i1545 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1542, ptr nonnull align 4 %src.i1546, i64 %alen.i701, i1 false)
  %dst_i.i1547 = ptrtoint ptr %dst.i1542 to i64
  %tagged.i1548 = or disjoint i64 %dst_i.i1547, 1
  %out.i1549 = insertvalue %ArchxStr %common.ret.op.i676, i64 %tagged.i1548, 1
  br label %archx_str_concat.exit759

calc_tot.i706:                                    ; preds = %chk_bz.i704
  %tot.i707 = add nuw nsw i64 %blen.i702, %alen.i701
  %too_big.i708 = icmp ugt i64 %tot.i707, 2147483647
  br i1 %too_big.i708, label %oom.i737, label %mat_a.i709

oom.i737:                                         ; preds = %alloc_heap.i723, %calc_tot.i706
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i709:                                       ; preds = %calc_tot.i706
  %ashort.i710 = icmp ult i64 %alen.i701, 13
  br i1 %ashort.i710, label %mat_a_short.i751, label %mat_a_long.i711

mat_a_short.i751:                                 ; preds = %mat_a.i709
  %ap4.i752 = lshr i64 %aw0.i697, 32
  %ap4_32.i753 = trunc i64 %ap4.i752 to i32
  store i32 %ap4_32.i753, ptr %atmp.i694, align 4
  %atmp4.i754 = getelementptr inbounds i8, ptr %atmp.i694, i64 4
  store i64 %aw1.i698, ptr %atmp4.i754, align 4
  br label %mat_b.i714

mat_a_long.i711:                                  ; preds = %mat_a.i709
  %araw.i712 = and i64 %aw1.i698, -4
  %alptr.i713 = inttoptr i64 %araw.i712 to ptr
  br label %mat_b.i714

mat_b.i714:                                       ; preds = %mat_a_long.i711, %mat_a_short.i751
  %aptr.i715 = phi ptr [ %atmp.i694, %mat_a_short.i751 ], [ %alptr.i713, %mat_a_long.i711 ]
  %bshort.i716 = icmp ult i64 %blen.i702, 13
  br i1 %bshort.i716, label %mat_b_short.i747, label %mat_b_long.i717

mat_b_short.i747:                                 ; preds = %mat_b.i714
  %bp4.i748 = lshr i64 %bw0.i699, 32
  %bp4_32.i749 = trunc i64 %bp4.i748 to i32
  store i32 %bp4_32.i749, ptr %btmp.i695, align 4
  %btmp4.i750 = getelementptr inbounds i8, ptr %btmp.i695, i64 4
  store i64 %bw1.i700, ptr %btmp4.i750, align 4
  br label %build.i720

mat_b_long.i717:                                  ; preds = %mat_b.i714
  %braw.i718 = and i64 %bw1.i700, -4
  %blptr.i719 = inttoptr i64 %braw.i718 to ptr
  br label %build.i720

build.i720:                                       ; preds = %mat_b_long.i717, %mat_b_short.i747
  %bptr.i721 = phi ptr [ %btmp.i695, %mat_b_short.i747 ], [ %blptr.i719, %mat_b_long.i717 ]
  %fits_sso.i722 = icmp ult i64 %tot.i707, 13
  br i1 %fits_sso.i722, label %build_sso.i738, label %alloc_heap.i723

build_sso.i738:                                   ; preds = %build.i720
  %out_sso8.i739 = getelementptr inbounds i8, ptr %out_sso.i696, i64 8
  %tot32.i740 = trunc i64 %tot.i707 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i696, i8 0, i64 16, i1 false)
  store i32 %tot32.i740, ptr %out_sso.i696, align 8
  %sso_dst_a.i741 = getelementptr inbounds i8, ptr %out_sso.i696, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i741, ptr nonnull align 1 %aptr.i715, i64 %alen.i701, i1 false)
  %sso_dst_b.i742 = getelementptr inbounds i8, ptr %sso_dst_a.i741, i64 %alen.i701
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i742, ptr nonnull align 1 %bptr.i721, i64 %blen.i702, i1 false)
  %rw0.i743 = load i64, ptr %out_sso.i696, align 8
  %rw1.i744 = load i64, ptr %out_sso8.i739, align 8
  %rs0.i745 = insertvalue %ArchxStr poison, i64 %rw0.i743, 0
  %rs1.i746 = insertvalue %ArchxStr %rs0.i745, i64 %rw1.i744, 1
  br label %archx_str_concat.exit759

alloc_heap.i723:                                  ; preds = %build.i720
  %hp.i724 = call noalias align 16 ptr @malloc(i64 %tot.i707)
  %hnull.i725 = icmp eq ptr %hp.i724, null
  br i1 %hnull.i725, label %oom.i737, label %copy_long.i726

copy_long.i726:                                   ; preds = %alloc_heap.i723
  %hp_i.i727 = ptrtoint ptr %hp.i724 to i64
  %htagged.i728 = or disjoint i64 %hp_i.i727, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i724, ptr nonnull align 1 %aptr.i715, i64 %alen.i701, i1 false)
  %dst_b.i729 = getelementptr inbounds i8, ptr %hp.i724, i64 %alen.i701
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i729, ptr nonnull align 1 %bptr.i721, i64 %blen.i702, i1 false)
  %pref32.i730 = load i32, ptr %hp.i724, align 16
  %pref64.i731 = zext i32 %pref32.i730 to i64
  %pref_sh.i732 = shl nuw i64 %pref64.i731, 32
  %w0_out.i733 = or disjoint i64 %pref_sh.i732, %tot.i707
  %ls0.i734 = insertvalue %ArchxStr poison, i64 %w0_out.i733, 0
  %ls1.i735 = insertvalue %ArchxStr %ls0.i734, i64 %htagged.i728, 1
  br label %archx_str_concat.exit759

archx_str_concat.exit759:                         ; preds = %copy.i1544, %ret_a_clone.i755, %copy.i1525, %ret_b_clone.i757, %build_sso.i738, %copy_long.i726
  %common.ret.op.i736 = phi %ArchxStr [ %rs1.i746, %build_sso.i738 ], [ %ls1.i735, %copy_long.i726 ], [ %out.i1530, %copy.i1525 ], [ %common.ret.op.i.i1504, %ret_b_clone.i757 ], [ %out.i1549, %copy.i1544 ], [ %common.ret.op.i676, %ret_a_clone.i755 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i694)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i695)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i696)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i760)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i762)
  %aw0.i763 = extractvalue %ArchxStr %common.ret.op.i736, 0
  %aw1.i764 = extractvalue %ArchxStr %common.ret.op.i736, 1
  %alen.i765 = and i64 %aw0.i763, 4294967295
  %az.i766 = icmp eq i64 %alen.i765, 0
  br i1 %az.i766, label %archx_str_concat.exit813, label %chk_bz.i767

chk_bz.i767:                                      ; preds = %archx_str_concat.exit759
  %tot.i769 = add nuw nsw i64 %alen.i765, 5
  %too_big.i770 = icmp ugt i64 %alen.i765, 2147483642
  br i1 %too_big.i770, label %oom.i797, label %mat_a.i771

oom.i797:                                         ; preds = %alloc_heap.i783, %chk_bz.i767
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i771:                                       ; preds = %chk_bz.i767
  %ashort.i772 = icmp ult i64 %alen.i765, 13
  br i1 %ashort.i772, label %mat_b.i776, label %mat_b.i776.thread

mat_b.i776.thread:                                ; preds = %mat_a.i771
  %araw.i774 = and i64 %aw1.i764, -4
  %alptr.i775 = inttoptr i64 %araw.i774 to ptr
  br label %alloc_heap.i783

mat_b.i776:                                       ; preds = %mat_a.i771
  %ap4.i808 = lshr i64 %aw0.i763, 32
  %ap4_32.i809 = trunc i64 %ap4.i808 to i32
  store i32 %ap4_32.i809, ptr %atmp.i760, align 4
  %atmp4.i810 = getelementptr inbounds i8, ptr %atmp.i760, i64 4
  store i64 %aw1.i764, ptr %atmp4.i810, align 4
  %fits_sso.i782 = icmp ult i64 %alen.i765, 8
  br i1 %fits_sso.i782, label %build_sso.i798, label %alloc_heap.i783

build_sso.i798:                                   ; preds = %mat_b.i776
  %out_sso8.i799 = getelementptr inbounds i8, ptr %out_sso.i762, i64 8
  %tot32.i800 = trunc i64 %tot.i769 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i762, i8 0, i64 16, i1 false)
  store i32 %tot32.i800, ptr %out_sso.i762, align 8
  %sso_dst_a.i801 = getelementptr inbounds i8, ptr %out_sso.i762, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i801, ptr nonnull align 4 %atmp.i760, i64 %alen.i765, i1 false)
  %sso_dst_b.i802 = getelementptr inbounds i8, ptr %sso_dst_a.i801, i64 %alen.i765
  store i32 1886745632, ptr %sso_dst_b.i802, align 1
  %btmp.i761.sroa.5.0.sso_dst_b.i802.sroa_idx = getelementptr inbounds i8, ptr %sso_dst_b.i802, i64 4
  store i8 61, ptr %btmp.i761.sroa.5.0.sso_dst_b.i802.sroa_idx, align 1
  %rw0.i803 = load i64, ptr %out_sso.i762, align 8
  %rw1.i804 = load i64, ptr %out_sso8.i799, align 8
  %rs0.i805 = insertvalue %ArchxStr poison, i64 %rw0.i803, 0
  %rs1.i806 = insertvalue %ArchxStr %rs0.i805, i64 %rw1.i804, 1
  br label %archx_str_concat.exit813

alloc_heap.i783:                                  ; preds = %mat_b.i776.thread, %mat_b.i776
  %aptr.i7771987 = phi ptr [ %alptr.i775, %mat_b.i776.thread ], [ %atmp.i760, %mat_b.i776 ]
  %hp.i784 = call noalias align 16 ptr @malloc(i64 %tot.i769)
  %hnull.i785 = icmp eq ptr %hp.i784, null
  br i1 %hnull.i785, label %oom.i797, label %copy_long.i786

copy_long.i786:                                   ; preds = %alloc_heap.i783
  %hp_i.i787 = ptrtoint ptr %hp.i784 to i64
  %htagged.i788 = or disjoint i64 %hp_i.i787, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i784, ptr nonnull align 1 %aptr.i7771987, i64 %alen.i765, i1 false)
  %dst_b.i789 = getelementptr inbounds i8, ptr %hp.i784, i64 %alen.i765
  store i32 1886745632, ptr %dst_b.i789, align 1
  %btmp.i761.sroa.5.0.dst_b.i789.sroa_idx = getelementptr inbounds i8, ptr %dst_b.i789, i64 4
  store i8 61, ptr %btmp.i761.sroa.5.0.dst_b.i789.sroa_idx, align 1
  %pref32.i790 = load i32, ptr %hp.i784, align 16
  %pref64.i791 = zext i32 %pref32.i790 to i64
  %pref_sh.i792 = shl nuw i64 %pref64.i791, 32
  %w0_out.i793 = or disjoint i64 %pref_sh.i792, %tot.i769
  %ls0.i794 = insertvalue %ArchxStr poison, i64 %w0_out.i793, 0
  %ls1.i795 = insertvalue %ArchxStr %ls0.i794, i64 %htagged.i788, 1
  br label %archx_str_concat.exit813

archx_str_concat.exit813:                         ; preds = %archx_str_concat.exit759, %build_sso.i798, %copy_long.i786
  %common.ret.op.i796 = phi %ArchxStr [ %rs1.i806, %build_sso.i798 ], [ %ls1.i795, %copy_long.i786 ], [ { i64 8103510785310851077, i64 61 }, %archx_str_concat.exit759 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i760)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i762)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i814)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i816)
  %aw0.i817 = extractvalue %ArchxStr %common.ret.op.i796, 0
  %aw1.i818 = extractvalue %ArchxStr %common.ret.op.i796, 1
  %alen.i819 = and i64 %aw0.i817, 4294967295
  %az.i820 = icmp eq i64 %alen.i819, 0
  br i1 %az.i820, label %archx_str_concat.exit867, label %chk_bz.i821

chk_bz.i821:                                      ; preds = %archx_str_concat.exit813
  %tot.i823 = add nuw nsw i64 %alen.i819, 5
  %too_big.i824 = icmp ugt i64 %alen.i819, 2147483642
  br i1 %too_big.i824, label %oom.i851, label %mat_a.i825

oom.i851:                                         ; preds = %alloc_heap.i837, %chk_bz.i821
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i825:                                       ; preds = %chk_bz.i821
  %ashort.i826 = icmp ult i64 %alen.i819, 13
  br i1 %ashort.i826, label %mat_b.i830, label %mat_b.i830.thread

mat_b.i830.thread:                                ; preds = %mat_a.i825
  %araw.i828 = and i64 %aw1.i818, -4
  %alptr.i829 = inttoptr i64 %araw.i828 to ptr
  br label %alloc_heap.i837

mat_b.i830:                                       ; preds = %mat_a.i825
  %ap4.i862 = lshr i64 %aw0.i817, 32
  %ap4_32.i863 = trunc i64 %ap4.i862 to i32
  store i32 %ap4_32.i863, ptr %atmp.i814, align 4
  %atmp4.i864 = getelementptr inbounds i8, ptr %atmp.i814, i64 4
  store i64 %aw1.i818, ptr %atmp4.i864, align 4
  %fits_sso.i836 = icmp ult i64 %alen.i819, 8
  br i1 %fits_sso.i836, label %build_sso.i852, label %alloc_heap.i837

build_sso.i852:                                   ; preds = %mat_b.i830
  %out_sso8.i853 = getelementptr inbounds i8, ptr %out_sso.i816, i64 8
  %tot32.i854 = trunc i64 %tot.i823 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i816, i8 0, i64 16, i1 false)
  store i32 %tot32.i854, ptr %out_sso.i816, align 8
  %sso_dst_a.i855 = getelementptr inbounds i8, ptr %out_sso.i816, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i855, ptr nonnull align 4 %atmp.i814, i64 %alen.i819, i1 false)
  %sso_dst_b.i856 = getelementptr inbounds i8, ptr %sso_dst_a.i855, i64 %alen.i819
  store i32 1751347809, ptr %sso_dst_b.i856, align 1
  %btmp.i815.sroa.5.0.sso_dst_b.i856.sroa_idx = getelementptr inbounds i8, ptr %sso_dst_b.i856, i64 4
  store i8 120, ptr %btmp.i815.sroa.5.0.sso_dst_b.i856.sroa_idx, align 1
  %rw0.i857 = load i64, ptr %out_sso.i816, align 8
  %rw1.i858 = load i64, ptr %out_sso8.i853, align 8
  %rs0.i859 = insertvalue %ArchxStr poison, i64 %rw0.i857, 0
  %rs1.i860 = insertvalue %ArchxStr %rs0.i859, i64 %rw1.i858, 1
  br label %archx_str_concat.exit867

alloc_heap.i837:                                  ; preds = %mat_b.i830.thread, %mat_b.i830
  %aptr.i8311990 = phi ptr [ %alptr.i829, %mat_b.i830.thread ], [ %atmp.i814, %mat_b.i830 ]
  %hp.i838 = call noalias align 16 ptr @malloc(i64 %tot.i823)
  %hnull.i839 = icmp eq ptr %hp.i838, null
  br i1 %hnull.i839, label %oom.i851, label %copy_long.i840

copy_long.i840:                                   ; preds = %alloc_heap.i837
  %hp_i.i841 = ptrtoint ptr %hp.i838 to i64
  %htagged.i842 = or disjoint i64 %hp_i.i841, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i838, ptr nonnull align 1 %aptr.i8311990, i64 %alen.i819, i1 false)
  %dst_b.i843 = getelementptr inbounds i8, ptr %hp.i838, i64 %alen.i819
  store i32 1751347809, ptr %dst_b.i843, align 1
  %btmp.i815.sroa.5.0.dst_b.i843.sroa_idx = getelementptr inbounds i8, ptr %dst_b.i843, i64 4
  store i8 120, ptr %btmp.i815.sroa.5.0.dst_b.i843.sroa_idx, align 1
  %pref32.i844 = load i32, ptr %hp.i838, align 16
  %pref64.i845 = zext i32 %pref32.i844 to i64
  %pref_sh.i846 = shl nuw i64 %pref64.i845, 32
  %w0_out.i847 = or disjoint i64 %pref_sh.i846, %tot.i823
  %ls0.i848 = insertvalue %ArchxStr poison, i64 %w0_out.i847, 0
  %ls1.i849 = insertvalue %ArchxStr %ls0.i848, i64 %htagged.i842, 1
  br label %archx_str_concat.exit867

archx_str_concat.exit867:                         ; preds = %archx_str_concat.exit813, %build_sso.i852, %copy_long.i840
  %common.ret.op.i850 = phi %ArchxStr [ %rs1.i860, %build_sso.i852 ], [ %ls1.i849, %copy_long.i840 ], [ { i64 7521981563576254469, i64 120 }, %archx_str_concat.exit813 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i814)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i816)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i868)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i870)
  %aw0.i871 = extractvalue %ArchxStr %common.ret.op.i850, 0
  %aw1.i872 = extractvalue %ArchxStr %common.ret.op.i850, 1
  %alen.i873 = and i64 %aw0.i871, 4294967295
  %az.i874 = icmp eq i64 %alen.i873, 0
  br i1 %az.i874, label %archx_str_concat.exit921, label %chk_bz.i875

chk_bz.i875:                                      ; preds = %archx_str_concat.exit867
  %tot.i877 = add nuw nsw i64 %alen.i873, 1
  %too_big.i878 = icmp ugt i64 %alen.i873, 2147483646
  br i1 %too_big.i878, label %oom.i905, label %mat_a.i879

oom.i905:                                         ; preds = %alloc_heap.i891, %chk_bz.i875
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i879:                                       ; preds = %chk_bz.i875
  %ashort.i880 = icmp ult i64 %alen.i873, 13
  br i1 %ashort.i880, label %mat_b.i884, label %mat_b.i884.thread

mat_b.i884.thread:                                ; preds = %mat_a.i879
  %araw.i882 = and i64 %aw1.i872, -4
  %alptr.i883 = inttoptr i64 %araw.i882 to ptr
  br label %alloc_heap.i891

mat_b.i884:                                       ; preds = %mat_a.i879
  %ap4.i916 = lshr i64 %aw0.i871, 32
  %ap4_32.i917 = trunc i64 %ap4.i916 to i32
  store i32 %ap4_32.i917, ptr %atmp.i868, align 4
  %atmp4.i918 = getelementptr inbounds i8, ptr %atmp.i868, i64 4
  store i64 %aw1.i872, ptr %atmp4.i918, align 4
  %fits_sso.i890.not = icmp eq i64 %alen.i873, 12
  br i1 %fits_sso.i890.not, label %alloc_heap.i891, label %build_sso.i906

build_sso.i906:                                   ; preds = %mat_b.i884
  %out_sso8.i907 = getelementptr inbounds i8, ptr %out_sso.i870, i64 8
  %tot32.i908 = trunc i64 %tot.i877 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i870, i8 0, i64 16, i1 false)
  store i32 %tot32.i908, ptr %out_sso.i870, align 8
  %sso_dst_a.i909 = getelementptr inbounds i8, ptr %out_sso.i870, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i909, ptr nonnull align 4 %atmp.i868, i64 %alen.i873, i1 false)
  %sso_dst_b.i910 = getelementptr inbounds i8, ptr %sso_dst_a.i909, i64 %alen.i873
  store i8 58, ptr %sso_dst_b.i910, align 1
  %rw0.i911 = load i64, ptr %out_sso.i870, align 8
  %rw1.i912 = load i64, ptr %out_sso8.i907, align 8
  %rs0.i913 = insertvalue %ArchxStr poison, i64 %rw0.i911, 0
  %rs1.i914 = insertvalue %ArchxStr %rs0.i913, i64 %rw1.i912, 1
  br label %archx_str_concat.exit921

alloc_heap.i891:                                  ; preds = %mat_b.i884.thread, %mat_b.i884
  %aptr.i8851993 = phi ptr [ %alptr.i883, %mat_b.i884.thread ], [ %atmp.i868, %mat_b.i884 ]
  %hp.i892 = call noalias align 16 ptr @malloc(i64 %tot.i877)
  %hnull.i893 = icmp eq ptr %hp.i892, null
  br i1 %hnull.i893, label %oom.i905, label %copy_long.i894

copy_long.i894:                                   ; preds = %alloc_heap.i891
  %hp_i.i895 = ptrtoint ptr %hp.i892 to i64
  %htagged.i896 = or disjoint i64 %hp_i.i895, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i892, ptr nonnull align 1 %aptr.i8851993, i64 %alen.i873, i1 false)
  %dst_b.i897 = getelementptr inbounds i8, ptr %hp.i892, i64 %alen.i873
  store i8 58, ptr %dst_b.i897, align 1
  %pref32.i898 = load i32, ptr %hp.i892, align 16
  %pref64.i899 = zext i32 %pref32.i898 to i64
  %pref_sh.i900 = shl nuw i64 %pref64.i899, 32
  %w0_out.i901 = or disjoint i64 %pref_sh.i900, %tot.i877
  %ls0.i902 = insertvalue %ArchxStr poison, i64 %w0_out.i901, 0
  %ls1.i903 = insertvalue %ArchxStr %ls0.i902, i64 %htagged.i896, 1
  br label %archx_str_concat.exit921

archx_str_concat.exit921:                         ; preds = %archx_str_concat.exit867, %build_sso.i906, %copy_long.i894
  %common.ret.op.i904 = phi %ArchxStr [ %rs1.i914, %build_sso.i906 ], [ %ls1.i903, %copy_long.i894 ], [ { i64 249108103169, i64 0 }, %archx_str_concat.exit867 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i868)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i870)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i922)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i924)
  %aw0.i925 = extractvalue %ArchxStr %common.ret.op.i904, 0
  %aw1.i926 = extractvalue %ArchxStr %common.ret.op.i904, 1
  %alen.i927 = and i64 %aw0.i925, 4294967295
  %az.i928 = icmp eq i64 %alen.i927, 0
  br i1 %az.i928, label %archx_str_concat.exit975, label %chk_bz.i929

chk_bz.i929:                                      ; preds = %archx_str_concat.exit921
  %tot.i931 = add nuw nsw i64 %alen.i927, 4
  %too_big.i932 = icmp ugt i64 %alen.i927, 2147483643
  br i1 %too_big.i932, label %oom.i959, label %mat_a.i933

oom.i959:                                         ; preds = %alloc_heap.i945, %chk_bz.i929
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i933:                                       ; preds = %chk_bz.i929
  %ashort.i934 = icmp ult i64 %alen.i927, 13
  br i1 %ashort.i934, label %mat_b.i938, label %mat_b.i938.thread

mat_b.i938.thread:                                ; preds = %mat_a.i933
  %araw.i936 = and i64 %aw1.i926, -4
  %alptr.i937 = inttoptr i64 %araw.i936 to ptr
  br label %alloc_heap.i945

mat_b.i938:                                       ; preds = %mat_a.i933
  %ap4.i970 = lshr i64 %aw0.i925, 32
  %ap4_32.i971 = trunc i64 %ap4.i970 to i32
  store i32 %ap4_32.i971, ptr %atmp.i922, align 4
  %atmp4.i972 = getelementptr inbounds i8, ptr %atmp.i922, i64 4
  store i64 %aw1.i926, ptr %atmp4.i972, align 4
  %fits_sso.i944 = icmp ult i64 %alen.i927, 9
  br i1 %fits_sso.i944, label %build_sso.i960, label %alloc_heap.i945

build_sso.i960:                                   ; preds = %mat_b.i938
  %out_sso8.i961 = getelementptr inbounds i8, ptr %out_sso.i924, i64 8
  %tot32.i962 = trunc i64 %tot.i931 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i924, i8 0, i64 16, i1 false)
  store i32 %tot32.i962, ptr %out_sso.i924, align 8
  %sso_dst_a.i963 = getelementptr inbounds i8, ptr %out_sso.i924, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i963, ptr nonnull align 4 %atmp.i922, i64 %alen.i927, i1 false)
  %sso_dst_b.i964 = getelementptr inbounds i8, ptr %sso_dst_a.i963, i64 %alen.i927
  store i32 1702195828, ptr %sso_dst_b.i964, align 1
  %rw0.i965 = load i64, ptr %out_sso.i924, align 8
  %rw1.i966 = load i64, ptr %out_sso8.i961, align 8
  %rs0.i967 = insertvalue %ArchxStr poison, i64 %rw0.i965, 0
  %rs1.i968 = insertvalue %ArchxStr %rs0.i967, i64 %rw1.i966, 1
  br label %archx_str_concat.exit975

alloc_heap.i945:                                  ; preds = %mat_b.i938.thread, %mat_b.i938
  %aptr.i9391996 = phi ptr [ %alptr.i937, %mat_b.i938.thread ], [ %atmp.i922, %mat_b.i938 ]
  %hp.i946 = call noalias align 16 ptr @malloc(i64 %tot.i931)
  %hnull.i947 = icmp eq ptr %hp.i946, null
  br i1 %hnull.i947, label %oom.i959, label %copy_long.i948

copy_long.i948:                                   ; preds = %alloc_heap.i945
  %hp_i.i949 = ptrtoint ptr %hp.i946 to i64
  %htagged.i950 = or disjoint i64 %hp_i.i949, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i946, ptr nonnull align 1 %aptr.i9391996, i64 %alen.i927, i1 false)
  %dst_b.i951 = getelementptr inbounds i8, ptr %hp.i946, i64 %alen.i927
  store i32 1702195828, ptr %dst_b.i951, align 1
  %pref32.i952 = load i32, ptr %hp.i946, align 16
  %pref64.i953 = zext i32 %pref32.i952 to i64
  %pref_sh.i954 = shl nuw i64 %pref64.i953, 32
  %w0_out.i955 = or disjoint i64 %pref_sh.i954, %tot.i931
  %ls0.i956 = insertvalue %ArchxStr poison, i64 %w0_out.i955, 0
  %ls1.i957 = insertvalue %ArchxStr %ls0.i956, i64 %htagged.i950, 1
  br label %archx_str_concat.exit975

archx_str_concat.exit975:                         ; preds = %archx_str_concat.exit921, %build_sso.i960, %copy_long.i948
  %common.ret.op.i958 = phi %ArchxStr [ %rs1.i968, %build_sso.i960 ], [ %ls1.i957, %copy_long.i948 ], [ { i64 7310875412647641092, i64 0 }, %archx_str_concat.exit921 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i922)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i924)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i976)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i978)
  %aw0.i979 = extractvalue %ArchxStr %common.ret.op.i958, 0
  %aw1.i980 = extractvalue %ArchxStr %common.ret.op.i958, 1
  %alen.i981 = and i64 %aw0.i979, 4294967295
  %az.i982 = icmp eq i64 %alen.i981, 0
  br i1 %az.i982, label %archx_str_concat.exit1029, label %chk_bz.i983

chk_bz.i983:                                      ; preds = %archx_str_concat.exit975
  %tot.i985 = add nuw nsw i64 %alen.i981, 5
  %too_big.i986 = icmp ugt i64 %alen.i981, 2147483642
  br i1 %too_big.i986, label %oom.i1013, label %mat_a.i987

oom.i1013:                                        ; preds = %alloc_heap.i999, %chk_bz.i983
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i987:                                       ; preds = %chk_bz.i983
  %ashort.i988 = icmp ult i64 %alen.i981, 13
  br i1 %ashort.i988, label %mat_b.i992, label %mat_b.i992.thread

mat_b.i992.thread:                                ; preds = %mat_a.i987
  %araw.i990 = and i64 %aw1.i980, -4
  %alptr.i991 = inttoptr i64 %araw.i990 to ptr
  br label %alloc_heap.i999

mat_b.i992:                                       ; preds = %mat_a.i987
  %ap4.i1024 = lshr i64 %aw0.i979, 32
  %ap4_32.i1025 = trunc i64 %ap4.i1024 to i32
  store i32 %ap4_32.i1025, ptr %atmp.i976, align 4
  %atmp4.i1026 = getelementptr inbounds i8, ptr %atmp.i976, i64 4
  store i64 %aw1.i980, ptr %atmp4.i1026, align 4
  %fits_sso.i998 = icmp ult i64 %alen.i981, 8
  br i1 %fits_sso.i998, label %build_sso.i1014, label %alloc_heap.i999

build_sso.i1014:                                  ; preds = %mat_b.i992
  %out_sso8.i1015 = getelementptr inbounds i8, ptr %out_sso.i978, i64 8
  %tot32.i1016 = trunc i64 %tot.i985 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i978, i8 0, i64 16, i1 false)
  store i32 %tot32.i1016, ptr %out_sso.i978, align 8
  %sso_dst_a.i1017 = getelementptr inbounds i8, ptr %out_sso.i978, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i1017, ptr nonnull align 4 %atmp.i976, i64 %alen.i981, i1 false)
  %sso_dst_b.i1018 = getelementptr inbounds i8, ptr %sso_dst_a.i1017, i64 %alen.i981
  store i32 1852140576, ptr %sso_dst_b.i1018, align 1
  %btmp.i977.sroa.5.0.sso_dst_b.i1018.sroa_idx = getelementptr inbounds i8, ptr %sso_dst_b.i1018, i64 4
  store i8 61, ptr %btmp.i977.sroa.5.0.sso_dst_b.i1018.sroa_idx, align 1
  %rw0.i1019 = load i64, ptr %out_sso.i978, align 8
  %rw1.i1020 = load i64, ptr %out_sso8.i1015, align 8
  %rs0.i1021 = insertvalue %ArchxStr poison, i64 %rw0.i1019, 0
  %rs1.i1022 = insertvalue %ArchxStr %rs0.i1021, i64 %rw1.i1020, 1
  br label %archx_str_concat.exit1029

alloc_heap.i999:                                  ; preds = %mat_b.i992.thread, %mat_b.i992
  %aptr.i9931999 = phi ptr [ %alptr.i991, %mat_b.i992.thread ], [ %atmp.i976, %mat_b.i992 ]
  %hp.i1000 = call noalias align 16 ptr @malloc(i64 %tot.i985)
  %hnull.i1001 = icmp eq ptr %hp.i1000, null
  br i1 %hnull.i1001, label %oom.i1013, label %copy_long.i1002

copy_long.i1002:                                  ; preds = %alloc_heap.i999
  %hp_i.i1003 = ptrtoint ptr %hp.i1000 to i64
  %htagged.i1004 = or disjoint i64 %hp_i.i1003, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i1000, ptr nonnull align 1 %aptr.i9931999, i64 %alen.i981, i1 false)
  %dst_b.i1005 = getelementptr inbounds i8, ptr %hp.i1000, i64 %alen.i981
  store i32 1852140576, ptr %dst_b.i1005, align 1
  %btmp.i977.sroa.5.0.dst_b.i1005.sroa_idx = getelementptr inbounds i8, ptr %dst_b.i1005, i64 4
  store i8 61, ptr %btmp.i977.sroa.5.0.dst_b.i1005.sroa_idx, align 1
  %pref32.i1006 = load i32, ptr %hp.i1000, align 16
  %pref64.i1007 = zext i32 %pref32.i1006 to i64
  %pref_sh.i1008 = shl nuw i64 %pref64.i1007, 32
  %w0_out.i1009 = or disjoint i64 %pref_sh.i1008, %tot.i985
  %ls0.i1010 = insertvalue %ArchxStr poison, i64 %w0_out.i1009, 0
  %ls1.i1011 = insertvalue %ArchxStr %ls0.i1010, i64 %htagged.i1004, 1
  br label %archx_str_concat.exit1029

archx_str_concat.exit1029:                        ; preds = %archx_str_concat.exit975, %build_sso.i1014, %copy_long.i1002
  %common.ret.op.i1012 = phi %ArchxStr [ %rs1.i1022, %build_sso.i1014 ], [ %ls1.i1011, %copy_long.i1002 ], [ { i64 7954883201514602501, i64 61 }, %archx_str_concat.exit975 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i976)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i978)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1558)
  %n32.i1559 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1558, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 3)
  %len.i1560 = sext i32 %n32.i1559 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1557)
  %z.i.i1561 = icmp slt i32 %n32.i1559, 1
  br i1 %z.i.i1561, label %archx_str_from_int.exit1585, label %chk_sso.i.i1562

oom.i.i1577:                                      ; preds = %alloc_heap.i.i1564
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1562:                                  ; preds = %archx_str_concat.exit1029
  %short.i.i1563 = icmp ult i32 %n32.i1559, 13
  br i1 %short.i.i1563, label %pack_sso.i.i1578, label %alloc_heap.i.i1564

pack_sso.i.i1578:                                 ; preds = %chk_sso.i.i1562
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1557, i8 0, i64 16, i1 false)
  store i32 %n32.i1559, ptr %sso.i.i1557, align 8
  %sso.i.i1557.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1557, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1557.4.sroa_idx, ptr nonnull align 8 %buf.i1558, i64 %len.i1560, i1 false)
  %sso.i.i1557.0.sso.i.i1557.0.sso.i.i1557.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1580 = load i64, ptr %sso.i.i1557, align 8
  %sso.i.i1557.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1557, i64 8
  %sso.i.i1557.8.sso.i.i1557.8.sso.i.i1557.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1582 = load i64, ptr %sso.i.i1557.8.sroa_idx, align 8
  %ss0.i.i1583 = insertvalue %ArchxStr poison, i64 %sso.i.i1557.0.sso.i.i1557.0.sso.i.i1557.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1580, 0
  %ss1.i.i1584 = insertvalue %ArchxStr %ss0.i.i1583, i64 %sso.i.i1557.8.sso.i.i1557.8.sso.i.i1557.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1582, 1
  br label %archx_str_from_int.exit1585

alloc_heap.i.i1564:                               ; preds = %chk_sso.i.i1562
  %hp.i.i1565 = call noalias align 16 ptr @malloc(i64 %len.i1560)
  %hnull.i.i1566 = icmp eq ptr %hp.i.i1565, null
  br i1 %hnull.i.i1566, label %oom.i.i1577, label %copy_long.i.i1567

copy_long.i.i1567:                                ; preds = %alloc_heap.i.i1564
  %hp_i.i.i1568 = ptrtoint ptr %hp.i.i1565 to i64
  %htagged.i.i1569 = or disjoint i64 %hp_i.i.i1568, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1565, ptr nonnull align 8 %buf.i1558, i64 %len.i1560, i1 false)
  %pref32.i.i1570 = load i32, ptr %hp.i.i1565, align 16
  %pref64.i.i1571 = zext i32 %pref32.i.i1570 to i64
  %pref_sh.i.i1572 = shl nuw i64 %pref64.i.i1571, 32
  %w0_out.i.i1573 = or disjoint i64 %pref_sh.i.i1572, %len.i1560
  %ls0.i.i1574 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1573, 0
  %ls1.i.i1575 = insertvalue %ArchxStr %ls0.i.i1574, i64 %htagged.i.i1569, 1
  br label %archx_str_from_int.exit1585

archx_str_from_int.exit1585:                      ; preds = %archx_str_concat.exit1029, %pack_sso.i.i1578, %copy_long.i.i1567
  %common.ret.op.i.i1576 = phi %ArchxStr [ %ss1.i.i1584, %pack_sso.i.i1578 ], [ %ls1.i.i1575, %copy_long.i.i1567 ], [ zeroinitializer, %archx_str_concat.exit1029 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1557)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1558)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i1030)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1031)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i1032)
  %aw0.i1033 = extractvalue %ArchxStr %common.ret.op.i1012, 0
  %aw1.i1034 = extractvalue %ArchxStr %common.ret.op.i1012, 1
  %bw0.i1035 = extractvalue %ArchxStr %common.ret.op.i.i1576, 0
  %bw1.i1036 = extractvalue %ArchxStr %common.ret.op.i.i1576, 1
  %alen.i1037 = and i64 %aw0.i1033, 4294967295
  %blen.i1038 = and i64 %bw0.i1035, 4294967295
  %az.i1039 = icmp eq i64 %alen.i1037, 0
  br i1 %az.i1039, label %ret_b_clone.i1093, label %chk_bz.i1040

ret_b_clone.i1093:                                ; preds = %archx_str_from_int.exit1585
  %long.i1588 = icmp ult i64 %blen.i1038, 13
  %tag.i1592 = and i64 %bw1.i1036, 3
  %owned.not.i1593 = icmp eq i64 %tag.i1592, 0
  %or.cond2072 = select i1 %long.i1588, i1 true, i1 %owned.not.i1593
  br i1 %or.cond2072, label %archx_str_concat.exit1095, label %dup_heap.i1594

dup_heap.i1594:                                   ; preds = %ret_b_clone.i1093
  %dst.i1595 = call noalias align 16 ptr @malloc(i64 %blen.i1038)
  %isnull.i1596 = icmp eq ptr %dst.i1595, null
  br i1 %isnull.i1596, label %oom.i1603, label %copy.i1597

oom.i1603:                                        ; preds = %dup_heap.i1594
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1597:                                       ; preds = %dup_heap.i1594
  %src_i.i1598 = and i64 %bw1.i1036, -4
  %src.i1599 = inttoptr i64 %src_i.i1598 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1595, ptr nonnull align 4 %src.i1599, i64 %blen.i1038, i1 false)
  %dst_i.i1600 = ptrtoint ptr %dst.i1595 to i64
  %tagged.i1601 = or disjoint i64 %dst_i.i1600, 1
  %out.i1602 = insertvalue %ArchxStr %common.ret.op.i.i1576, i64 %tagged.i1601, 1
  br label %archx_str_concat.exit1095

chk_bz.i1040:                                     ; preds = %archx_str_from_int.exit1585
  %bz.i1041 = icmp eq i64 %blen.i1038, 0
  br i1 %bz.i1041, label %ret_a_clone.i1091, label %calc_tot.i1042

ret_a_clone.i1091:                                ; preds = %chk_bz.i1040
  %long.i1607 = icmp ult i64 %alen.i1037, 13
  %tag.i1611 = and i64 %aw1.i1034, 3
  %owned.not.i1612 = icmp eq i64 %tag.i1611, 0
  %or.cond2073 = select i1 %long.i1607, i1 true, i1 %owned.not.i1612
  br i1 %or.cond2073, label %archx_str_concat.exit1095, label %dup_heap.i1613

dup_heap.i1613:                                   ; preds = %ret_a_clone.i1091
  %dst.i1614 = call noalias align 16 ptr @malloc(i64 %alen.i1037)
  %isnull.i1615 = icmp eq ptr %dst.i1614, null
  br i1 %isnull.i1615, label %oom.i1622, label %copy.i1616

oom.i1622:                                        ; preds = %dup_heap.i1613
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1616:                                       ; preds = %dup_heap.i1613
  %src_i.i1617 = and i64 %aw1.i1034, -4
  %src.i1618 = inttoptr i64 %src_i.i1617 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1614, ptr nonnull align 4 %src.i1618, i64 %alen.i1037, i1 false)
  %dst_i.i1619 = ptrtoint ptr %dst.i1614 to i64
  %tagged.i1620 = or disjoint i64 %dst_i.i1619, 1
  %out.i1621 = insertvalue %ArchxStr %common.ret.op.i1012, i64 %tagged.i1620, 1
  br label %archx_str_concat.exit1095

calc_tot.i1042:                                   ; preds = %chk_bz.i1040
  %tot.i1043 = add nuw nsw i64 %blen.i1038, %alen.i1037
  %too_big.i1044 = icmp ugt i64 %tot.i1043, 2147483647
  br i1 %too_big.i1044, label %oom.i1073, label %mat_a.i1045

oom.i1073:                                        ; preds = %alloc_heap.i1059, %calc_tot.i1042
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1045:                                      ; preds = %calc_tot.i1042
  %ashort.i1046 = icmp ult i64 %alen.i1037, 13
  br i1 %ashort.i1046, label %mat_a_short.i1087, label %mat_a_long.i1047

mat_a_short.i1087:                                ; preds = %mat_a.i1045
  %ap4.i1088 = lshr i64 %aw0.i1033, 32
  %ap4_32.i1089 = trunc i64 %ap4.i1088 to i32
  store i32 %ap4_32.i1089, ptr %atmp.i1030, align 4
  %atmp4.i1090 = getelementptr inbounds i8, ptr %atmp.i1030, i64 4
  store i64 %aw1.i1034, ptr %atmp4.i1090, align 4
  br label %mat_b.i1050

mat_a_long.i1047:                                 ; preds = %mat_a.i1045
  %araw.i1048 = and i64 %aw1.i1034, -4
  %alptr.i1049 = inttoptr i64 %araw.i1048 to ptr
  br label %mat_b.i1050

mat_b.i1050:                                      ; preds = %mat_a_long.i1047, %mat_a_short.i1087
  %aptr.i1051 = phi ptr [ %atmp.i1030, %mat_a_short.i1087 ], [ %alptr.i1049, %mat_a_long.i1047 ]
  %bshort.i1052 = icmp ult i64 %blen.i1038, 13
  br i1 %bshort.i1052, label %mat_b_short.i1083, label %mat_b_long.i1053

mat_b_short.i1083:                                ; preds = %mat_b.i1050
  %bp4.i1084 = lshr i64 %bw0.i1035, 32
  %bp4_32.i1085 = trunc i64 %bp4.i1084 to i32
  store i32 %bp4_32.i1085, ptr %btmp.i1031, align 4
  %btmp4.i1086 = getelementptr inbounds i8, ptr %btmp.i1031, i64 4
  store i64 %bw1.i1036, ptr %btmp4.i1086, align 4
  br label %build.i1056

mat_b_long.i1053:                                 ; preds = %mat_b.i1050
  %braw.i1054 = and i64 %bw1.i1036, -4
  %blptr.i1055 = inttoptr i64 %braw.i1054 to ptr
  br label %build.i1056

build.i1056:                                      ; preds = %mat_b_long.i1053, %mat_b_short.i1083
  %bptr.i1057 = phi ptr [ %btmp.i1031, %mat_b_short.i1083 ], [ %blptr.i1055, %mat_b_long.i1053 ]
  %fits_sso.i1058 = icmp ult i64 %tot.i1043, 13
  br i1 %fits_sso.i1058, label %build_sso.i1074, label %alloc_heap.i1059

build_sso.i1074:                                  ; preds = %build.i1056
  %out_sso8.i1075 = getelementptr inbounds i8, ptr %out_sso.i1032, i64 8
  %tot32.i1076 = trunc i64 %tot.i1043 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i1032, i8 0, i64 16, i1 false)
  store i32 %tot32.i1076, ptr %out_sso.i1032, align 8
  %sso_dst_a.i1077 = getelementptr inbounds i8, ptr %out_sso.i1032, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i1077, ptr nonnull align 1 %aptr.i1051, i64 %alen.i1037, i1 false)
  %sso_dst_b.i1078 = getelementptr inbounds i8, ptr %sso_dst_a.i1077, i64 %alen.i1037
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i1078, ptr nonnull align 1 %bptr.i1057, i64 %blen.i1038, i1 false)
  %rw0.i1079 = load i64, ptr %out_sso.i1032, align 8
  %rw1.i1080 = load i64, ptr %out_sso8.i1075, align 8
  %rs0.i1081 = insertvalue %ArchxStr poison, i64 %rw0.i1079, 0
  %rs1.i1082 = insertvalue %ArchxStr %rs0.i1081, i64 %rw1.i1080, 1
  br label %archx_str_concat.exit1095

alloc_heap.i1059:                                 ; preds = %build.i1056
  %hp.i1060 = call noalias align 16 ptr @malloc(i64 %tot.i1043)
  %hnull.i1061 = icmp eq ptr %hp.i1060, null
  br i1 %hnull.i1061, label %oom.i1073, label %copy_long.i1062

copy_long.i1062:                                  ; preds = %alloc_heap.i1059
  %hp_i.i1063 = ptrtoint ptr %hp.i1060 to i64
  %htagged.i1064 = or disjoint i64 %hp_i.i1063, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i1060, ptr nonnull align 1 %aptr.i1051, i64 %alen.i1037, i1 false)
  %dst_b.i1065 = getelementptr inbounds i8, ptr %hp.i1060, i64 %alen.i1037
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i1065, ptr nonnull align 1 %bptr.i1057, i64 %blen.i1038, i1 false)
  %pref32.i1066 = load i32, ptr %hp.i1060, align 16
  %pref64.i1067 = zext i32 %pref32.i1066 to i64
  %pref_sh.i1068 = shl nuw i64 %pref64.i1067, 32
  %w0_out.i1069 = or disjoint i64 %pref_sh.i1068, %tot.i1043
  %ls0.i1070 = insertvalue %ArchxStr poison, i64 %w0_out.i1069, 0
  %ls1.i1071 = insertvalue %ArchxStr %ls0.i1070, i64 %htagged.i1064, 1
  br label %archx_str_concat.exit1095

archx_str_concat.exit1095:                        ; preds = %copy.i1616, %ret_a_clone.i1091, %copy.i1597, %ret_b_clone.i1093, %build_sso.i1074, %copy_long.i1062
  %common.ret.op.i1072 = phi %ArchxStr [ %rs1.i1082, %build_sso.i1074 ], [ %ls1.i1071, %copy_long.i1062 ], [ %out.i1602, %copy.i1597 ], [ %common.ret.op.i.i1576, %ret_b_clone.i1093 ], [ %out.i1621, %copy.i1616 ], [ %common.ret.op.i1012, %ret_a_clone.i1091 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i1030)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i1031)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i1032)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1624)
  %w0.i1625 = extractvalue %ArchxStr %common.ret.op.i1072, 0
  %w1.i1626 = extractvalue %ArchxStr %common.ret.op.i1072, 1
  %len.i1627 = and i64 %w0.i1625, 4294967295
  %short.i1628 = icmp ult i64 %len.i1627, 13
  br i1 %short.i1628, label %emit.i1649, label %emit.thread.i1629

emit.thread.i1629:                                ; preds = %archx_str_concat.exit1095
  %raw.i1630 = and i64 %w1.i1626, -4
  %lptr.i1631 = inttoptr i64 %raw.i1630 to ptr
  br label %chk_nul.i1632

emit.i1649:                                       ; preds = %archx_str_concat.exit1095
  %p4.i1650 = lshr i64 %w0.i1625, 32
  %p4_32.i1651 = trunc i64 %p4.i1650 to i32
  store i32 %p4_32.i1651, ptr %tmp.i1624, align 4
  %tmp4.i1652 = getelementptr inbounds i8, ptr %tmp.i1624, i64 4
  store i64 %w1.i1626, ptr %tmp4.i1652, align 4
  %pos.not.i1653 = icmp eq i64 %len.i1627, 0
  br i1 %pos.not.i1653, label %do_nl.i1644, label %chk_nul.i1632

chk_nul.i1632:                                    ; preds = %emit.i1649, %emit.thread.i1629
  %data3.i1633 = phi ptr [ %lptr.i1631, %emit.thread.i1629 ], [ %tmp.i1624, %emit.i1649 ]
  %nul.i1634 = call ptr @memchr(ptr nonnull %data3.i1633, i32 0, i64 %len.i1627)
  %has_nul.not.i1635 = icmp eq ptr %nul.i1634, null
  br i1 %has_nul.not.i1635, label %fast_printf.i1646, label %byte_loop.i1636

fast_printf.i1646:                                ; preds = %chk_nul.i1632
  %len32.i1647 = trunc i64 %w0.i1625 to i32
  %np.i1648 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1647, ptr nonnull %data3.i1633)
  br label %archx_str_print.exit1654

byte_loop.i1636:                                  ; preds = %chk_nul.i1632, %byte_loop.i1636
  %bi.i1637 = phi i64 [ %bnext.i1642, %byte_loop.i1636 ], [ 0, %chk_nul.i1632 ]
  %bp.i1638 = getelementptr inbounds i8, ptr %data3.i1633, i64 %bi.i1637
  %ch8.i1639 = load i8, ptr %bp.i1638, align 1
  %ch32.i1640 = zext i8 %ch8.i1639 to i32
  %pc.i1641 = call i32 @putchar(i32 %ch32.i1640)
  %bnext.i1642 = add nuw nsw i64 %bi.i1637, 1
  %exitcond.not.i1643 = icmp eq i64 %bnext.i1642, %len.i1627
  br i1 %exitcond.not.i1643, label %do_nl.i1644, label %byte_loop.i1636

do_nl.i1644:                                      ; preds = %byte_loop.i1636, %emit.i1649
  %nc.i1645 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1654

archx_str_print.exit1654:                         ; preds = %fast_printf.i1646, %do_nl.i1644
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1624)
  %tag.i149 = and i64 %w1.i1626, 1
  %owned.not.i150 = icmp eq i64 %tag.i149, 0
  %or.cond2074 = select i1 %short.i1628, i1 true, i1 %owned.not.i150
  br i1 %or.cond2074, label %archx_str_drop.exit154, label %do_free.i151

do_free.i151:                                     ; preds = %archx_str_print.exit1654
  %raw.i152 = and i64 %w1.i1626, -2
  %ptr.i153 = inttoptr i64 %raw.i152 to ptr
  call void @free(ptr %ptr.i153)
  br label %archx_str_drop.exit154

archx_str_drop.exit154:                           ; preds = %archx_str_print.exit1654, %do_free.i151
  %long.i157 = icmp ult i64 %blen.i1038, 13
  %tag.i160 = and i64 %bw1.i1036, 1
  %owned.not.i161 = icmp eq i64 %tag.i160, 0
  %or.cond2075 = select i1 %long.i157, i1 true, i1 %owned.not.i161
  br i1 %or.cond2075, label %archx_str_drop.exit165, label %do_free.i162

do_free.i162:                                     ; preds = %archx_str_drop.exit154
  %raw.i163 = and i64 %bw1.i1036, -2
  %ptr.i164 = inttoptr i64 %raw.i163 to ptr
  call void @free(ptr %ptr.i164)
  br label %archx_str_drop.exit165

archx_str_drop.exit165:                           ; preds = %archx_str_drop.exit154, %do_free.i162
  %long.i168 = icmp ult i64 %alen.i1037, 13
  %tag.i171 = and i64 %aw1.i1034, 1
  %owned.not.i172 = icmp eq i64 %tag.i171, 0
  %or.cond2076 = select i1 %long.i168, i1 true, i1 %owned.not.i172
  br i1 %or.cond2076, label %archx_str_drop.exit176, label %do_free.i173

do_free.i173:                                     ; preds = %archx_str_drop.exit165
  %raw.i174 = and i64 %aw1.i1034, -2
  %ptr.i175 = inttoptr i64 %raw.i174 to ptr
  call void @free(ptr %ptr.i175)
  br label %archx_str_drop.exit176

archx_str_drop.exit176:                           ; preds = %archx_str_drop.exit165, %do_free.i173
  %long.i179 = icmp ult i64 %alen.i981, 13
  %tag.i182 = and i64 %aw1.i980, 1
  %owned.not.i183 = icmp eq i64 %tag.i182, 0
  %or.cond2077 = select i1 %long.i179, i1 true, i1 %owned.not.i183
  br i1 %or.cond2077, label %archx_str_drop.exit187, label %do_free.i184

do_free.i184:                                     ; preds = %archx_str_drop.exit176
  %raw.i185 = and i64 %aw1.i980, -2
  %ptr.i186 = inttoptr i64 %raw.i185 to ptr
  call void @free(ptr %ptr.i186)
  br label %archx_str_drop.exit187

archx_str_drop.exit187:                           ; preds = %archx_str_drop.exit176, %do_free.i184
  %long.i190 = icmp ult i64 %alen.i927, 13
  %tag.i193 = and i64 %aw1.i926, 1
  %owned.not.i194 = icmp eq i64 %tag.i193, 0
  %or.cond2078 = select i1 %long.i190, i1 true, i1 %owned.not.i194
  br i1 %or.cond2078, label %archx_str_drop.exit198, label %do_free.i195

do_free.i195:                                     ; preds = %archx_str_drop.exit187
  %raw.i196 = and i64 %aw1.i926, -2
  %ptr.i197 = inttoptr i64 %raw.i196 to ptr
  call void @free(ptr %ptr.i197)
  br label %archx_str_drop.exit198

archx_str_drop.exit198:                           ; preds = %archx_str_drop.exit187, %do_free.i195
  %long.i201 = icmp ult i64 %alen.i873, 13
  %tag.i204 = and i64 %aw1.i872, 1
  %owned.not.i205 = icmp eq i64 %tag.i204, 0
  %or.cond2079 = select i1 %long.i201, i1 true, i1 %owned.not.i205
  br i1 %or.cond2079, label %archx_str_drop.exit209, label %do_free.i206

do_free.i206:                                     ; preds = %archx_str_drop.exit198
  %raw.i207 = and i64 %aw1.i872, -2
  %ptr.i208 = inttoptr i64 %raw.i207 to ptr
  call void @free(ptr %ptr.i208)
  br label %archx_str_drop.exit209

archx_str_drop.exit209:                           ; preds = %archx_str_drop.exit198, %do_free.i206
  %long.i212 = icmp ult i64 %alen.i819, 13
  %tag.i215 = and i64 %aw1.i818, 1
  %owned.not.i216 = icmp eq i64 %tag.i215, 0
  %or.cond2080 = select i1 %long.i212, i1 true, i1 %owned.not.i216
  br i1 %or.cond2080, label %archx_str_drop.exit220, label %do_free.i217

do_free.i217:                                     ; preds = %archx_str_drop.exit209
  %raw.i218 = and i64 %aw1.i818, -2
  %ptr.i219 = inttoptr i64 %raw.i218 to ptr
  call void @free(ptr %ptr.i219)
  br label %archx_str_drop.exit220

archx_str_drop.exit220:                           ; preds = %archx_str_drop.exit209, %do_free.i217
  %long.i223 = icmp ult i64 %alen.i765, 13
  %tag.i226 = and i64 %aw1.i764, 1
  %owned.not.i227 = icmp eq i64 %tag.i226, 0
  %or.cond2081 = select i1 %long.i223, i1 true, i1 %owned.not.i227
  br i1 %or.cond2081, label %archx_str_drop.exit231, label %do_free.i228

do_free.i228:                                     ; preds = %archx_str_drop.exit220
  %raw.i229 = and i64 %aw1.i764, -2
  %ptr.i230 = inttoptr i64 %raw.i229 to ptr
  call void @free(ptr %ptr.i230)
  br label %archx_str_drop.exit231

archx_str_drop.exit231:                           ; preds = %archx_str_drop.exit220, %do_free.i228
  %long.i234 = icmp ult i64 %blen.i702, 13
  %tag.i237 = and i64 %bw1.i700, 1
  %owned.not.i238 = icmp eq i64 %tag.i237, 0
  %or.cond2082 = select i1 %long.i234, i1 true, i1 %owned.not.i238
  br i1 %or.cond2082, label %archx_str_drop.exit242, label %do_free.i239

do_free.i239:                                     ; preds = %archx_str_drop.exit231
  %raw.i240 = and i64 %bw1.i700, -2
  %ptr.i241 = inttoptr i64 %raw.i240 to ptr
  call void @free(ptr %ptr.i241)
  br label %archx_str_drop.exit242

archx_str_drop.exit242:                           ; preds = %archx_str_drop.exit231, %do_free.i239
  %long.i245 = icmp ult i64 %alen.i701, 13
  %tag.i248 = and i64 %aw1.i698, 1
  %owned.not.i249 = icmp eq i64 %tag.i248, 0
  %or.cond2083 = select i1 %long.i245, i1 true, i1 %owned.not.i249
  br i1 %or.cond2083, label %archx_str_drop.exit253, label %do_free.i250

do_free.i250:                                     ; preds = %archx_str_drop.exit242
  %raw.i251 = and i64 %aw1.i698, -2
  %ptr.i252 = inttoptr i64 %raw.i251 to ptr
  call void @free(ptr %ptr.i252)
  br label %archx_str_drop.exit253

archx_str_drop.exit253:                           ; preds = %archx_str_drop.exit242, %do_free.i250
  %long.i256 = icmp ult i64 %alen.i645, 13
  %tag.i259 = and i64 %aw1.i644, 1
  %owned.not.i260 = icmp eq i64 %tag.i259, 0
  %or.cond2084 = select i1 %long.i256, i1 true, i1 %owned.not.i260
  br i1 %or.cond2084, label %archx_str_drop.exit264, label %do_free.i261

do_free.i261:                                     ; preds = %archx_str_drop.exit253
  %raw.i262 = and i64 %aw1.i644, -2
  %ptr.i263 = inttoptr i64 %raw.i262 to ptr
  call void @free(ptr %ptr.i263)
  br label %archx_str_drop.exit264

archx_str_drop.exit264:                           ; preds = %archx_str_drop.exit253, %do_free.i261
  %long.i267 = icmp ult i64 %blen.i591, 13
  %tag.i270 = and i64 %bw1.i590, 1
  %owned.not.i271 = icmp eq i64 %tag.i270, 0
  %or.cond2085 = select i1 %long.i267, i1 true, i1 %owned.not.i271
  br i1 %or.cond2085, label %archx_str_drop.exit275, label %do_free.i272

do_free.i272:                                     ; preds = %archx_str_drop.exit264
  %raw.i273 = and i64 %bw1.i590, -2
  %ptr.i274 = inttoptr i64 %raw.i273 to ptr
  call void @free(ptr %ptr.i274)
  br label %archx_str_drop.exit275

archx_str_drop.exit275:                           ; preds = %archx_str_drop.exit264, %do_free.i272
  %t6.i = load i64, ptr %t0, align 16
  %t8.i = icmp sgt i64 %t6.i, 20
  br i1 %t8.i, label %archx_fn_14_enums_matching_7_find_gt.exit, label %enum.step.2.i

enum.step.2.i:                                    ; preds = %archx_str_drop.exit275
  %t6.1.i = load i64, ptr %t3, align 8
  %t8.1.i = icmp sgt i64 %t6.1.i, 20
  br i1 %t8.1.i, label %archx_fn_14_enums_matching_7_find_gt.exit.thread2005, label %enum.step.2.1.i

enum.step.2.1.i:                                  ; preds = %enum.step.2.i
  %t6.2.i = load i64, ptr %t4, align 16
  %t8.2.i = icmp sgt i64 %t6.2.i, 20
  br i1 %t8.2.i, label %archx_fn_14_enums_matching_7_find_gt.exit.thread2005, label %enum.step.2.2.i

enum.step.2.2.i:                                  ; preds = %enum.step.2.1.i
  %t6.3.i = load i64, ptr %t5, align 8
  %t8.3.i = icmp sgt i64 %t6.3.i, 20
  br i1 %t8.3.i, label %archx_fn_14_enums_matching_7_find_gt.exit.thread2005, label %enum.step.2.3.i

enum.step.2.3.i:                                  ; preds = %enum.step.2.2.i
  %t6.4.i = load i64, ptr %t6, align 16
  %t8.4.i = icmp sgt i64 %t6.4.i, 20
  br i1 %t8.4.i, label %archx_fn_14_enums_matching_7_find_gt.exit.thread2005, label %enum.step.2.i1658

archx_fn_14_enums_matching_7_find_gt.exit.thread2005: ; preds = %enum.step.2.i, %enum.step.2.1.i, %enum.step.2.2.i, %enum.step.2.3.i
  %enum.pos.2.03.lcssa.i.ph = phi i64 [ 4, %enum.step.2.3.i ], [ 3, %enum.step.2.2.i ], [ 2, %enum.step.2.1.i ], [ 1, %enum.step.2.i ]
  %t11.i2007 = insertvalue { i1, i64 } { i1 true, i64 undef }, i64 %enum.pos.2.03.lcssa.i.ph, 1
  br label %enum.step.2.i1658

archx_fn_14_enums_matching_7_find_gt.exit:        ; preds = %archx_str_drop.exit275
  %t8.i1657 = icmp ugt i64 %t6.i, 500
  br i1 %t8.i1657, label %if.then.4.i1675, label %enum.step.2.i1658

if.then.4.i1675:                                  ; preds = %enum.step.2.3.i1670, %enum.step.2.2.i1666, %enum.step.2.1.i1662, %enum.step.2.i1658, %archx_fn_14_enums_matching_7_find_gt.exit
  %common.ret.op.i16552003 = phi { i1, i64 } [ { i1 true, i64 0 }, %archx_fn_14_enums_matching_7_find_gt.exit ], [ %common.ret.op.i16552004, %enum.step.2.i1658 ], [ %common.ret.op.i16552004, %enum.step.2.1.i1662 ], [ %common.ret.op.i16552004, %enum.step.2.2.i1666 ], [ %common.ret.op.i16552004, %enum.step.2.3.i1670 ]
  %enum.pos.2.03.lcssa.i1676 = phi i64 [ 0, %archx_fn_14_enums_matching_7_find_gt.exit ], [ 1, %enum.step.2.i1658 ], [ 2, %enum.step.2.1.i1662 ], [ 3, %enum.step.2.2.i1666 ], [ 4, %enum.step.2.3.i1670 ]
  %t11.i1677 = insertvalue { i1, i64 } { i1 true, i64 undef }, i64 %enum.pos.2.03.lcssa.i1676, 1
  br label %archx_fn_14_enums_matching_7_find_gt.exit1678

enum.step.2.i1658:                                ; preds = %enum.step.2.3.i, %archx_fn_14_enums_matching_7_find_gt.exit.thread2005, %archx_fn_14_enums_matching_7_find_gt.exit
  %common.ret.op.i16552004 = phi { i1, i64 } [ { i1 true, i64 0 }, %archx_fn_14_enums_matching_7_find_gt.exit ], [ %t11.i2007, %archx_fn_14_enums_matching_7_find_gt.exit.thread2005 ], [ zeroinitializer, %enum.step.2.3.i ]
  %t6.1.i1660 = load i64, ptr %t3, align 8
  %t8.1.i1661 = icmp sgt i64 %t6.1.i1660, 500
  br i1 %t8.1.i1661, label %if.then.4.i1675, label %enum.step.2.1.i1662

enum.step.2.1.i1662:                              ; preds = %enum.step.2.i1658
  %t6.2.i1664 = load i64, ptr %t4, align 16
  %t8.2.i1665 = icmp sgt i64 %t6.2.i1664, 500
  br i1 %t8.2.i1665, label %if.then.4.i1675, label %enum.step.2.2.i1666

enum.step.2.2.i1666:                              ; preds = %enum.step.2.1.i1662
  %t6.3.i1668 = load i64, ptr %t5, align 8
  %t8.3.i1669 = icmp sgt i64 %t6.3.i1668, 500
  br i1 %t8.3.i1669, label %if.then.4.i1675, label %enum.step.2.3.i1670

enum.step.2.3.i1670:                              ; preds = %enum.step.2.2.i1666
  %t6.4.i1672 = load i64, ptr %t6, align 16
  %t8.4.i1673 = icmp sgt i64 %t6.4.i1672, 500
  br i1 %t8.4.i1673, label %if.then.4.i1675, label %archx_fn_14_enums_matching_7_find_gt.exit1678

archx_fn_14_enums_matching_7_find_gt.exit1678:    ; preds = %if.then.4.i1675, %enum.step.2.3.i1670
  %common.ret.op.i16552002 = phi { i1, i64 } [ %common.ret.op.i16552003, %if.then.4.i1675 ], [ %common.ret.op.i16552004, %enum.step.2.3.i1670 ]
  %common.ret.op.i1674 = phi { i1, i64 } [ %t11.i1677, %if.then.4.i1675 ], [ zeroinitializer, %enum.step.2.3.i1670 ]
  %t57 = extractvalue { i1, i64 } %common.ret.op.i16552002, 0
  br i1 %t57, label %if.then.2, label %if.merge.4

if.then.2:                                        ; preds = %archx_fn_14_enums_matching_7_find_gt.exit1678
  %t58 = extractvalue { i1, i64 } %common.ret.op.i16552002, 1
  %t60 = icmp slt i64 %t58, 0
  %t61 = add i64 %t58, 5
  %t62 = select i1 %t60, i64 %t61, i64 %t58
  %t63 = icmp ugt i64 %t62, 4
  br i1 %t63, label %nidx.oob.5, label %nidx.ok.6

nidx.oob.5:                                       ; preds = %if.then.2
  call fastcc void @archx_bounds_fail(i64 %t58)
  unreachable

nidx.ok.6:                                        ; preds = %if.then.2
  %t65 = getelementptr inbounds i64, ptr %t0, i64 %t62
  %t66 = load i64, ptr %t65, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1680)
  %n32.i1681 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1680, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t66)
  %len.i1682 = sext i32 %n32.i1681 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1679)
  %z.i.i1683 = icmp slt i32 %n32.i1681, 1
  br i1 %z.i.i1683, label %archx_str_from_int.exit1707, label %chk_sso.i.i1684

oom.i.i1699:                                      ; preds = %alloc_heap.i.i1686
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1684:                                  ; preds = %nidx.ok.6
  %short.i.i1685 = icmp ult i32 %n32.i1681, 13
  br i1 %short.i.i1685, label %pack_sso.i.i1700, label %alloc_heap.i.i1686

pack_sso.i.i1700:                                 ; preds = %chk_sso.i.i1684
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1679, i8 0, i64 16, i1 false)
  store i32 %n32.i1681, ptr %sso.i.i1679, align 8
  %sso.i.i1679.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1679, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1679.4.sroa_idx, ptr nonnull align 8 %buf.i1680, i64 %len.i1682, i1 false)
  %sso.i.i1679.0.sso.i.i1679.0.sso.i.i1679.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1702 = load i64, ptr %sso.i.i1679, align 8
  %sso.i.i1679.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1679, i64 8
  %sso.i.i1679.8.sso.i.i1679.8.sso.i.i1679.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1704 = load i64, ptr %sso.i.i1679.8.sroa_idx, align 8
  %ss0.i.i1705 = insertvalue %ArchxStr poison, i64 %sso.i.i1679.0.sso.i.i1679.0.sso.i.i1679.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1702, 0
  %ss1.i.i1706 = insertvalue %ArchxStr %ss0.i.i1705, i64 %sso.i.i1679.8.sso.i.i1679.8.sso.i.i1679.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1704, 1
  br label %archx_str_from_int.exit1707

alloc_heap.i.i1686:                               ; preds = %chk_sso.i.i1684
  %hp.i.i1687 = call noalias align 16 ptr @malloc(i64 %len.i1682)
  %hnull.i.i1688 = icmp eq ptr %hp.i.i1687, null
  br i1 %hnull.i.i1688, label %oom.i.i1699, label %copy_long.i.i1689

copy_long.i.i1689:                                ; preds = %alloc_heap.i.i1686
  %hp_i.i.i1690 = ptrtoint ptr %hp.i.i1687 to i64
  %htagged.i.i1691 = or disjoint i64 %hp_i.i.i1690, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1687, ptr nonnull align 8 %buf.i1680, i64 %len.i1682, i1 false)
  %pref32.i.i1692 = load i32, ptr %hp.i.i1687, align 16
  %pref64.i.i1693 = zext i32 %pref32.i.i1692 to i64
  %pref_sh.i.i1694 = shl nuw i64 %pref64.i.i1693, 32
  %w0_out.i.i1695 = or disjoint i64 %pref_sh.i.i1694, %len.i1682
  %ls0.i.i1696 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1695, 0
  %ls1.i.i1697 = insertvalue %ArchxStr %ls0.i.i1696, i64 %htagged.i.i1691, 1
  br label %archx_str_from_int.exit1707

archx_str_from_int.exit1707:                      ; preds = %nidx.ok.6, %pack_sso.i.i1700, %copy_long.i.i1689
  %common.ret.op.i.i1698 = phi %ArchxStr [ %ss1.i.i1706, %pack_sso.i.i1700 ], [ %ls1.i.i1697, %copy_long.i.i1689 ], [ zeroinitializer, %nidx.ok.6 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1679)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1680)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1097)
  %bw0.i1099 = extractvalue %ArchxStr %common.ret.op.i.i1698, 0
  %bw1.i1100 = extractvalue %ArchxStr %common.ret.op.i.i1698, 1
  %blen.i1101 = and i64 %bw0.i1099, 4294967295
  %bz.i1103 = icmp eq i64 %blen.i1101, 0
  br i1 %bz.i1103, label %archx_str_concat.exit1149, label %calc_tot.i1104

calc_tot.i1104:                                   ; preds = %archx_str_from_int.exit1707
  %tot.i1105 = add nuw nsw i64 %blen.i1101, 6
  %too_big.i1106 = icmp ugt i64 %blen.i1101, 2147483641
  br i1 %too_big.i1106, label %oom.i1133, label %mat_a.i1107

oom.i1133:                                        ; preds = %alloc_heap.i1119, %calc_tot.i1104
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1107:                                      ; preds = %calc_tot.i1104
  %bshort.i1112 = icmp ult i64 %blen.i1101, 13
  br i1 %bshort.i1112, label %build.i1116, label %build.i1116.thread

build.i1116.thread:                               ; preds = %mat_a.i1107
  %braw.i1114 = and i64 %bw1.i1100, -4
  %blptr.i1115 = inttoptr i64 %braw.i1114 to ptr
  br label %alloc_heap.i1119

build.i1116:                                      ; preds = %mat_a.i1107
  %bp4.i1144 = lshr i64 %bw0.i1099, 32
  %bp4_32.i1145 = trunc i64 %bp4.i1144 to i32
  store i32 %bp4_32.i1145, ptr %btmp.i1097, align 4
  %btmp4.i1146 = getelementptr inbounds i8, ptr %btmp.i1097, i64 4
  store i64 %bw1.i1100, ptr %btmp4.i1146, align 4
  %fits_sso.i1118 = icmp ult i64 %blen.i1101, 7
  br i1 %fits_sso.i1118, label %build_sso.i1134, label %alloc_heap.i1119

build_sso.i1134:                                  ; preds = %build.i1116
  store i48 0, ptr %out_sso.i1098.sroa.6.sroa.5.sroa.0, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i1098.sroa.6.sroa.5.sroa.0, ptr nonnull align 4 %btmp.i1097, i64 %blen.i1101, i1 false)
  %out_sso.i1098.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i1105, 7959390400324567040
  %out_sso.i1098.sroa.6.sroa.5.sroa.0.0.out_sso.i1098.sroa.6.sroa.5.sroa.0.0.out_sso.i1098.sroa.6.sroa.5.sroa.0.0.out_sso.i1098.sroa.6.sroa.5.sroa.0.0.out_sso.i1098.sroa.6.sroa.5.0.out_sso.i1098.sroa.6.8.rw1.i1140 = load i48, ptr %out_sso.i1098.sroa.6.sroa.5.sroa.0, align 8
  %out_sso.i1098.sroa.6.sroa.5.0.insert.ext = zext i48 %out_sso.i1098.sroa.6.sroa.5.sroa.0.0.out_sso.i1098.sroa.6.sroa.5.sroa.0.0.out_sso.i1098.sroa.6.sroa.5.sroa.0.0.out_sso.i1098.sroa.6.sroa.5.sroa.0.0.out_sso.i1098.sroa.6.sroa.5.0.out_sso.i1098.sroa.6.8.rw1.i1140 to i64
  %out_sso.i1098.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i1098.sroa.6.sroa.5.0.insert.ext, 16
  %out_sso.i1098.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i1098.sroa.6.sroa.5.0.insert.shift, 15716
  %rs0.i1141 = insertvalue %ArchxStr poison, i64 %out_sso.i1098.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i1142 = insertvalue %ArchxStr %rs0.i1141, i64 %out_sso.i1098.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit1149

alloc_heap.i1119:                                 ; preds = %build.i1116.thread, %build.i1116
  %bptr.i11172228 = phi ptr [ %blptr.i1115, %build.i1116.thread ], [ %btmp.i1097, %build.i1116 ]
  %hp.i1120 = call noalias align 16 ptr @malloc(i64 %tot.i1105)
  %hnull.i1121 = icmp eq ptr %hp.i1120, null
  br i1 %hnull.i1121, label %oom.i1133, label %copy_long.i1122

copy_long.i1122:                                  ; preds = %alloc_heap.i1119
  %hp_i.i1123 = ptrtoint ptr %hp.i1120 to i64
  %htagged.i1124 = or disjoint i64 %hp_i.i1123, 1
  store i32 1853189990, ptr %hp.i1120, align 16
  %atmp.i1096.sroa.5.0.hp.i1120.sroa_idx = getelementptr inbounds i8, ptr %hp.i1120, i64 4
  store i16 15716, ptr %atmp.i1096.sroa.5.0.hp.i1120.sroa_idx, align 4
  %dst_b.i1125 = getelementptr inbounds i8, ptr %hp.i1120, i64 6
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 2 %dst_b.i1125, ptr nonnull align 1 %bptr.i11172228, i64 %blen.i1101, i1 false)
  %w0_out.i1129 = or disjoint i64 %tot.i1105, 7959390400324567040
  %ls0.i1130 = insertvalue %ArchxStr poison, i64 %w0_out.i1129, 0
  %ls1.i1131 = insertvalue %ArchxStr %ls0.i1130, i64 %htagged.i1124, 1
  br label %archx_str_concat.exit1149

archx_str_concat.exit1149:                        ; preds = %archx_str_from_int.exit1707, %build_sso.i1134, %copy_long.i1122
  %common.ret.op.i1132 = phi %ArchxStr [ %rs1.i1142, %build_sso.i1134 ], [ %ls1.i1131, %copy_long.i1122 ], [ { i64 7959390400324567046, i64 15716 }, %archx_str_from_int.exit1707 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i1097)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i1150)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i1152)
  %aw0.i1153 = extractvalue %ArchxStr %common.ret.op.i1132, 0
  %aw1.i1154 = extractvalue %ArchxStr %common.ret.op.i1132, 1
  %alen.i1155 = and i64 %aw0.i1153, 4294967295
  %az.i1156 = icmp eq i64 %alen.i1155, 0
  br i1 %az.i1156, label %archx_str_concat.exit1203, label %chk_bz.i1157

chk_bz.i1157:                                     ; preds = %archx_str_concat.exit1149
  %tot.i1159 = add nuw nsw i64 %alen.i1155, 4
  %too_big.i1160 = icmp ugt i64 %alen.i1155, 2147483643
  br i1 %too_big.i1160, label %oom.i1187, label %mat_a.i1161

oom.i1187:                                        ; preds = %alloc_heap.i1173, %chk_bz.i1157
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1161:                                      ; preds = %chk_bz.i1157
  %ashort.i1162 = icmp ult i64 %alen.i1155, 13
  br i1 %ashort.i1162, label %mat_b.i1166, label %mat_b.i1166.thread

mat_b.i1166.thread:                               ; preds = %mat_a.i1161
  %araw.i1164 = and i64 %aw1.i1154, -4
  %alptr.i1165 = inttoptr i64 %araw.i1164 to ptr
  br label %alloc_heap.i1173

mat_b.i1166:                                      ; preds = %mat_a.i1161
  %ap4.i1198 = lshr i64 %aw0.i1153, 32
  %ap4_32.i1199 = trunc i64 %ap4.i1198 to i32
  store i32 %ap4_32.i1199, ptr %atmp.i1150, align 4
  %atmp4.i1200 = getelementptr inbounds i8, ptr %atmp.i1150, i64 4
  store i64 %aw1.i1154, ptr %atmp4.i1200, align 4
  %fits_sso.i1172 = icmp ult i64 %alen.i1155, 9
  br i1 %fits_sso.i1172, label %build_sso.i1188, label %alloc_heap.i1173

build_sso.i1188:                                  ; preds = %mat_b.i1166
  %out_sso8.i1189 = getelementptr inbounds i8, ptr %out_sso.i1152, i64 8
  %tot32.i1190 = trunc i64 %tot.i1159 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i1152, i8 0, i64 16, i1 false)
  store i32 %tot32.i1190, ptr %out_sso.i1152, align 8
  %sso_dst_a.i1191 = getelementptr inbounds i8, ptr %out_sso.i1152, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i1191, ptr nonnull align 4 %atmp.i1150, i64 %alen.i1155, i1 false)
  %sso_dst_b.i1192 = getelementptr inbounds i8, ptr %sso_dst_a.i1191, i64 %alen.i1155
  store i32 544497952, ptr %sso_dst_b.i1192, align 1
  %rw0.i1193 = load i64, ptr %out_sso.i1152, align 8
  %rw1.i1194 = load i64, ptr %out_sso8.i1189, align 8
  %rs0.i1195 = insertvalue %ArchxStr poison, i64 %rw0.i1193, 0
  %rs1.i1196 = insertvalue %ArchxStr %rs0.i1195, i64 %rw1.i1194, 1
  br label %archx_str_concat.exit1203

alloc_heap.i1173:                                 ; preds = %mat_b.i1166.thread, %mat_b.i1166
  %aptr.i11672011 = phi ptr [ %alptr.i1165, %mat_b.i1166.thread ], [ %atmp.i1150, %mat_b.i1166 ]
  %hp.i1174 = call noalias align 16 ptr @malloc(i64 %tot.i1159)
  %hnull.i1175 = icmp eq ptr %hp.i1174, null
  br i1 %hnull.i1175, label %oom.i1187, label %copy_long.i1176

copy_long.i1176:                                  ; preds = %alloc_heap.i1173
  %hp_i.i1177 = ptrtoint ptr %hp.i1174 to i64
  %htagged.i1178 = or disjoint i64 %hp_i.i1177, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i1174, ptr nonnull align 1 %aptr.i11672011, i64 %alen.i1155, i1 false)
  %dst_b.i1179 = getelementptr inbounds i8, ptr %hp.i1174, i64 %alen.i1155
  store i32 544497952, ptr %dst_b.i1179, align 1
  %pref32.i1180 = load i32, ptr %hp.i1174, align 16
  %pref64.i1181 = zext i32 %pref32.i1180 to i64
  %pref_sh.i1182 = shl nuw i64 %pref64.i1181, 32
  %w0_out.i1183 = or disjoint i64 %pref_sh.i1182, %tot.i1159
  %ls0.i1184 = insertvalue %ArchxStr poison, i64 %w0_out.i1183, 0
  %ls1.i1185 = insertvalue %ArchxStr %ls0.i1184, i64 %htagged.i1178, 1
  br label %archx_str_concat.exit1203

archx_str_concat.exit1203:                        ; preds = %archx_str_concat.exit1149, %build_sso.i1188, %copy_long.i1176
  %common.ret.op.i1186 = phi %ArchxStr [ %rs1.i1196, %build_sso.i1188 ], [ %ls1.i1185, %copy_long.i1176 ], [ { i64 2338600896578977796, i64 0 }, %archx_str_concat.exit1149 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i1150)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i1152)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1711)
  %n32.i1712 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1711, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t58)
  %len.i1713 = sext i32 %n32.i1712 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1710)
  %z.i.i1714 = icmp slt i32 %n32.i1712, 1
  br i1 %z.i.i1714, label %archx_str_from_int.exit1738, label %chk_sso.i.i1715

oom.i.i1730:                                      ; preds = %alloc_heap.i.i1717
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1715:                                  ; preds = %archx_str_concat.exit1203
  %short.i.i1716 = icmp ult i32 %n32.i1712, 13
  br i1 %short.i.i1716, label %pack_sso.i.i1731, label %alloc_heap.i.i1717

pack_sso.i.i1731:                                 ; preds = %chk_sso.i.i1715
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1710, i8 0, i64 16, i1 false)
  store i32 %n32.i1712, ptr %sso.i.i1710, align 8
  %sso.i.i1710.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1710, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1710.4.sroa_idx, ptr nonnull align 8 %buf.i1711, i64 %len.i1713, i1 false)
  %sso.i.i1710.0.sso.i.i1710.0.sso.i.i1710.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1733 = load i64, ptr %sso.i.i1710, align 8
  %sso.i.i1710.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1710, i64 8
  %sso.i.i1710.8.sso.i.i1710.8.sso.i.i1710.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1735 = load i64, ptr %sso.i.i1710.8.sroa_idx, align 8
  %ss0.i.i1736 = insertvalue %ArchxStr poison, i64 %sso.i.i1710.0.sso.i.i1710.0.sso.i.i1710.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1733, 0
  %ss1.i.i1737 = insertvalue %ArchxStr %ss0.i.i1736, i64 %sso.i.i1710.8.sso.i.i1710.8.sso.i.i1710.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1735, 1
  br label %archx_str_from_int.exit1738

alloc_heap.i.i1717:                               ; preds = %chk_sso.i.i1715
  %hp.i.i1718 = call noalias align 16 ptr @malloc(i64 %len.i1713)
  %hnull.i.i1719 = icmp eq ptr %hp.i.i1718, null
  br i1 %hnull.i.i1719, label %oom.i.i1730, label %copy_long.i.i1720

copy_long.i.i1720:                                ; preds = %alloc_heap.i.i1717
  %hp_i.i.i1721 = ptrtoint ptr %hp.i.i1718 to i64
  %htagged.i.i1722 = or disjoint i64 %hp_i.i.i1721, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1718, ptr nonnull align 8 %buf.i1711, i64 %len.i1713, i1 false)
  %pref32.i.i1723 = load i32, ptr %hp.i.i1718, align 16
  %pref64.i.i1724 = zext i32 %pref32.i.i1723 to i64
  %pref_sh.i.i1725 = shl nuw i64 %pref64.i.i1724, 32
  %w0_out.i.i1726 = or disjoint i64 %pref_sh.i.i1725, %len.i1713
  %ls0.i.i1727 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1726, 0
  %ls1.i.i1728 = insertvalue %ArchxStr %ls0.i.i1727, i64 %htagged.i.i1722, 1
  br label %archx_str_from_int.exit1738

archx_str_from_int.exit1738:                      ; preds = %archx_str_concat.exit1203, %pack_sso.i.i1731, %copy_long.i.i1720
  %common.ret.op.i.i1729 = phi %ArchxStr [ %ss1.i.i1737, %pack_sso.i.i1731 ], [ %ls1.i.i1728, %copy_long.i.i1720 ], [ zeroinitializer, %archx_str_concat.exit1203 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1710)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1711)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i1204)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1205)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i1206)
  %aw0.i1207 = extractvalue %ArchxStr %common.ret.op.i1186, 0
  %aw1.i1208 = extractvalue %ArchxStr %common.ret.op.i1186, 1
  %bw0.i1209 = extractvalue %ArchxStr %common.ret.op.i.i1729, 0
  %bw1.i1210 = extractvalue %ArchxStr %common.ret.op.i.i1729, 1
  %alen.i1211 = and i64 %aw0.i1207, 4294967295
  %blen.i1212 = and i64 %bw0.i1209, 4294967295
  %az.i1213 = icmp eq i64 %alen.i1211, 0
  br i1 %az.i1213, label %ret_b_clone.i1267, label %chk_bz.i1214

ret_b_clone.i1267:                                ; preds = %archx_str_from_int.exit1738
  %long.i1741 = icmp ult i64 %blen.i1212, 13
  %tag.i1745 = and i64 %bw1.i1210, 3
  %owned.not.i1746 = icmp eq i64 %tag.i1745, 0
  %or.cond2086 = select i1 %long.i1741, i1 true, i1 %owned.not.i1746
  br i1 %or.cond2086, label %archx_str_concat.exit1269, label %dup_heap.i1747

dup_heap.i1747:                                   ; preds = %ret_b_clone.i1267
  %dst.i1748 = call noalias align 16 ptr @malloc(i64 %blen.i1212)
  %isnull.i1749 = icmp eq ptr %dst.i1748, null
  br i1 %isnull.i1749, label %oom.i1756, label %copy.i1750

oom.i1756:                                        ; preds = %dup_heap.i1747
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1750:                                       ; preds = %dup_heap.i1747
  %src_i.i1751 = and i64 %bw1.i1210, -4
  %src.i1752 = inttoptr i64 %src_i.i1751 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1748, ptr nonnull align 4 %src.i1752, i64 %blen.i1212, i1 false)
  %dst_i.i1753 = ptrtoint ptr %dst.i1748 to i64
  %tagged.i1754 = or disjoint i64 %dst_i.i1753, 1
  %out.i1755 = insertvalue %ArchxStr %common.ret.op.i.i1729, i64 %tagged.i1754, 1
  br label %archx_str_concat.exit1269

chk_bz.i1214:                                     ; preds = %archx_str_from_int.exit1738
  %bz.i1215 = icmp eq i64 %blen.i1212, 0
  br i1 %bz.i1215, label %ret_a_clone.i1265, label %calc_tot.i1216

ret_a_clone.i1265:                                ; preds = %chk_bz.i1214
  %long.i1760 = icmp ult i64 %alen.i1211, 13
  %tag.i1764 = and i64 %aw1.i1208, 3
  %owned.not.i1765 = icmp eq i64 %tag.i1764, 0
  %or.cond2087 = select i1 %long.i1760, i1 true, i1 %owned.not.i1765
  br i1 %or.cond2087, label %archx_str_concat.exit1269, label %dup_heap.i1766

dup_heap.i1766:                                   ; preds = %ret_a_clone.i1265
  %dst.i1767 = call noalias align 16 ptr @malloc(i64 %alen.i1211)
  %isnull.i1768 = icmp eq ptr %dst.i1767, null
  br i1 %isnull.i1768, label %oom.i1775, label %copy.i1769

oom.i1775:                                        ; preds = %dup_heap.i1766
  call fastcc void @archx_oom_fail()
  unreachable

copy.i1769:                                       ; preds = %dup_heap.i1766
  %src_i.i1770 = and i64 %aw1.i1208, -4
  %src.i1771 = inttoptr i64 %src_i.i1770 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i1767, ptr nonnull align 4 %src.i1771, i64 %alen.i1211, i1 false)
  %dst_i.i1772 = ptrtoint ptr %dst.i1767 to i64
  %tagged.i1773 = or disjoint i64 %dst_i.i1772, 1
  %out.i1774 = insertvalue %ArchxStr %common.ret.op.i1186, i64 %tagged.i1773, 1
  br label %archx_str_concat.exit1269

calc_tot.i1216:                                   ; preds = %chk_bz.i1214
  %tot.i1217 = add nuw nsw i64 %blen.i1212, %alen.i1211
  %too_big.i1218 = icmp ugt i64 %tot.i1217, 2147483647
  br i1 %too_big.i1218, label %oom.i1247, label %mat_a.i1219

oom.i1247:                                        ; preds = %alloc_heap.i1233, %calc_tot.i1216
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1219:                                      ; preds = %calc_tot.i1216
  %ashort.i1220 = icmp ult i64 %alen.i1211, 13
  br i1 %ashort.i1220, label %mat_a_short.i1261, label %mat_a_long.i1221

mat_a_short.i1261:                                ; preds = %mat_a.i1219
  %ap4.i1262 = lshr i64 %aw0.i1207, 32
  %ap4_32.i1263 = trunc i64 %ap4.i1262 to i32
  store i32 %ap4_32.i1263, ptr %atmp.i1204, align 4
  %atmp4.i1264 = getelementptr inbounds i8, ptr %atmp.i1204, i64 4
  store i64 %aw1.i1208, ptr %atmp4.i1264, align 4
  br label %mat_b.i1224

mat_a_long.i1221:                                 ; preds = %mat_a.i1219
  %araw.i1222 = and i64 %aw1.i1208, -4
  %alptr.i1223 = inttoptr i64 %araw.i1222 to ptr
  br label %mat_b.i1224

mat_b.i1224:                                      ; preds = %mat_a_long.i1221, %mat_a_short.i1261
  %aptr.i1225 = phi ptr [ %atmp.i1204, %mat_a_short.i1261 ], [ %alptr.i1223, %mat_a_long.i1221 ]
  %bshort.i1226 = icmp ult i64 %blen.i1212, 13
  br i1 %bshort.i1226, label %mat_b_short.i1257, label %mat_b_long.i1227

mat_b_short.i1257:                                ; preds = %mat_b.i1224
  %bp4.i1258 = lshr i64 %bw0.i1209, 32
  %bp4_32.i1259 = trunc i64 %bp4.i1258 to i32
  store i32 %bp4_32.i1259, ptr %btmp.i1205, align 4
  %btmp4.i1260 = getelementptr inbounds i8, ptr %btmp.i1205, i64 4
  store i64 %bw1.i1210, ptr %btmp4.i1260, align 4
  br label %build.i1230

mat_b_long.i1227:                                 ; preds = %mat_b.i1224
  %braw.i1228 = and i64 %bw1.i1210, -4
  %blptr.i1229 = inttoptr i64 %braw.i1228 to ptr
  br label %build.i1230

build.i1230:                                      ; preds = %mat_b_long.i1227, %mat_b_short.i1257
  %bptr.i1231 = phi ptr [ %btmp.i1205, %mat_b_short.i1257 ], [ %blptr.i1229, %mat_b_long.i1227 ]
  %fits_sso.i1232 = icmp ult i64 %tot.i1217, 13
  br i1 %fits_sso.i1232, label %build_sso.i1248, label %alloc_heap.i1233

build_sso.i1248:                                  ; preds = %build.i1230
  %out_sso8.i1249 = getelementptr inbounds i8, ptr %out_sso.i1206, i64 8
  %tot32.i1250 = trunc i64 %tot.i1217 to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i1206, i8 0, i64 16, i1 false)
  store i32 %tot32.i1250, ptr %out_sso.i1206, align 8
  %sso_dst_a.i1251 = getelementptr inbounds i8, ptr %out_sso.i1206, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i1251, ptr nonnull align 1 %aptr.i1225, i64 %alen.i1211, i1 false)
  %sso_dst_b.i1252 = getelementptr inbounds i8, ptr %sso_dst_a.i1251, i64 %alen.i1211
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i1252, ptr nonnull align 1 %bptr.i1231, i64 %blen.i1212, i1 false)
  %rw0.i1253 = load i64, ptr %out_sso.i1206, align 8
  %rw1.i1254 = load i64, ptr %out_sso8.i1249, align 8
  %rs0.i1255 = insertvalue %ArchxStr poison, i64 %rw0.i1253, 0
  %rs1.i1256 = insertvalue %ArchxStr %rs0.i1255, i64 %rw1.i1254, 1
  br label %archx_str_concat.exit1269

alloc_heap.i1233:                                 ; preds = %build.i1230
  %hp.i1234 = call noalias align 16 ptr @malloc(i64 %tot.i1217)
  %hnull.i1235 = icmp eq ptr %hp.i1234, null
  br i1 %hnull.i1235, label %oom.i1247, label %copy_long.i1236

copy_long.i1236:                                  ; preds = %alloc_heap.i1233
  %hp_i.i1237 = ptrtoint ptr %hp.i1234 to i64
  %htagged.i1238 = or disjoint i64 %hp_i.i1237, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i1234, ptr nonnull align 1 %aptr.i1225, i64 %alen.i1211, i1 false)
  %dst_b.i1239 = getelementptr inbounds i8, ptr %hp.i1234, i64 %alen.i1211
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i1239, ptr nonnull align 1 %bptr.i1231, i64 %blen.i1212, i1 false)
  %pref32.i1240 = load i32, ptr %hp.i1234, align 16
  %pref64.i1241 = zext i32 %pref32.i1240 to i64
  %pref_sh.i1242 = shl nuw i64 %pref64.i1241, 32
  %w0_out.i1243 = or disjoint i64 %pref_sh.i1242, %tot.i1217
  %ls0.i1244 = insertvalue %ArchxStr poison, i64 %w0_out.i1243, 0
  %ls1.i1245 = insertvalue %ArchxStr %ls0.i1244, i64 %htagged.i1238, 1
  br label %archx_str_concat.exit1269

archx_str_concat.exit1269:                        ; preds = %copy.i1769, %ret_a_clone.i1265, %copy.i1750, %ret_b_clone.i1267, %build_sso.i1248, %copy_long.i1236
  %common.ret.op.i1246 = phi %ArchxStr [ %rs1.i1256, %build_sso.i1248 ], [ %ls1.i1245, %copy_long.i1236 ], [ %out.i1755, %copy.i1750 ], [ %common.ret.op.i.i1729, %ret_b_clone.i1267 ], [ %out.i1774, %copy.i1769 ], [ %common.ret.op.i1186, %ret_a_clone.i1265 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i1204)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i1205)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i1206)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1777)
  %w0.i1778 = extractvalue %ArchxStr %common.ret.op.i1246, 0
  %w1.i1779 = extractvalue %ArchxStr %common.ret.op.i1246, 1
  %len.i1780 = and i64 %w0.i1778, 4294967295
  %short.i1781 = icmp ult i64 %len.i1780, 13
  br i1 %short.i1781, label %emit.i1802, label %emit.thread.i1782

emit.thread.i1782:                                ; preds = %archx_str_concat.exit1269
  %raw.i1783 = and i64 %w1.i1779, -4
  %lptr.i1784 = inttoptr i64 %raw.i1783 to ptr
  br label %chk_nul.i1785

emit.i1802:                                       ; preds = %archx_str_concat.exit1269
  %p4.i1803 = lshr i64 %w0.i1778, 32
  %p4_32.i1804 = trunc i64 %p4.i1803 to i32
  store i32 %p4_32.i1804, ptr %tmp.i1777, align 4
  %tmp4.i1805 = getelementptr inbounds i8, ptr %tmp.i1777, i64 4
  store i64 %w1.i1779, ptr %tmp4.i1805, align 4
  %pos.not.i1806 = icmp eq i64 %len.i1780, 0
  br i1 %pos.not.i1806, label %do_nl.i1797, label %chk_nul.i1785

chk_nul.i1785:                                    ; preds = %emit.i1802, %emit.thread.i1782
  %data3.i1786 = phi ptr [ %lptr.i1784, %emit.thread.i1782 ], [ %tmp.i1777, %emit.i1802 ]
  %nul.i1787 = call ptr @memchr(ptr nonnull %data3.i1786, i32 0, i64 %len.i1780)
  %has_nul.not.i1788 = icmp eq ptr %nul.i1787, null
  br i1 %has_nul.not.i1788, label %fast_printf.i1799, label %byte_loop.i1789

fast_printf.i1799:                                ; preds = %chk_nul.i1785
  %len32.i1800 = trunc i64 %w0.i1778 to i32
  %np.i1801 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1800, ptr nonnull %data3.i1786)
  br label %archx_str_print.exit1807

byte_loop.i1789:                                  ; preds = %chk_nul.i1785, %byte_loop.i1789
  %bi.i1790 = phi i64 [ %bnext.i1795, %byte_loop.i1789 ], [ 0, %chk_nul.i1785 ]
  %bp.i1791 = getelementptr inbounds i8, ptr %data3.i1786, i64 %bi.i1790
  %ch8.i1792 = load i8, ptr %bp.i1791, align 1
  %ch32.i1793 = zext i8 %ch8.i1792 to i32
  %pc.i1794 = call i32 @putchar(i32 %ch32.i1793)
  %bnext.i1795 = add nuw nsw i64 %bi.i1790, 1
  %exitcond.not.i1796 = icmp eq i64 %bnext.i1795, %len.i1780
  br i1 %exitcond.not.i1796, label %do_nl.i1797, label %byte_loop.i1789

do_nl.i1797:                                      ; preds = %byte_loop.i1789, %emit.i1802
  %nc.i1798 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1807

archx_str_print.exit1807:                         ; preds = %fast_printf.i1799, %do_nl.i1797
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1777)
  %tag.i281 = and i64 %w1.i1779, 1
  %owned.not.i282 = icmp eq i64 %tag.i281, 0
  %or.cond2088 = select i1 %short.i1781, i1 true, i1 %owned.not.i282
  br i1 %or.cond2088, label %archx_str_drop.exit286, label %do_free.i283

do_free.i283:                                     ; preds = %archx_str_print.exit1807
  %raw.i284 = and i64 %w1.i1779, -2
  %ptr.i285 = inttoptr i64 %raw.i284 to ptr
  call void @free(ptr %ptr.i285)
  br label %archx_str_drop.exit286

archx_str_drop.exit286:                           ; preds = %archx_str_print.exit1807, %do_free.i283
  %long.i289 = icmp ult i64 %blen.i1212, 13
  %tag.i292 = and i64 %bw1.i1210, 1
  %owned.not.i293 = icmp eq i64 %tag.i292, 0
  %or.cond2089 = select i1 %long.i289, i1 true, i1 %owned.not.i293
  br i1 %or.cond2089, label %archx_str_drop.exit297, label %do_free.i294

do_free.i294:                                     ; preds = %archx_str_drop.exit286
  %raw.i295 = and i64 %bw1.i1210, -2
  %ptr.i296 = inttoptr i64 %raw.i295 to ptr
  call void @free(ptr %ptr.i296)
  br label %archx_str_drop.exit297

archx_str_drop.exit297:                           ; preds = %archx_str_drop.exit286, %do_free.i294
  %long.i300 = icmp ult i64 %alen.i1211, 13
  %tag.i303 = and i64 %aw1.i1208, 1
  %owned.not.i304 = icmp eq i64 %tag.i303, 0
  %or.cond2090 = select i1 %long.i300, i1 true, i1 %owned.not.i304
  br i1 %or.cond2090, label %archx_str_drop.exit308, label %do_free.i305

do_free.i305:                                     ; preds = %archx_str_drop.exit297
  %raw.i306 = and i64 %aw1.i1208, -2
  %ptr.i307 = inttoptr i64 %raw.i306 to ptr
  call void @free(ptr %ptr.i307)
  br label %archx_str_drop.exit308

archx_str_drop.exit308:                           ; preds = %archx_str_drop.exit297, %do_free.i305
  %long.i311 = icmp ult i64 %alen.i1155, 13
  %tag.i314 = and i64 %aw1.i1154, 1
  %owned.not.i315 = icmp eq i64 %tag.i314, 0
  %or.cond2091 = select i1 %long.i311, i1 true, i1 %owned.not.i315
  br i1 %or.cond2091, label %archx_str_drop.exit319, label %do_free.i316

do_free.i316:                                     ; preds = %archx_str_drop.exit308
  %raw.i317 = and i64 %aw1.i1154, -2
  %ptr.i318 = inttoptr i64 %raw.i317 to ptr
  call void @free(ptr %ptr.i318)
  br label %archx_str_drop.exit319

archx_str_drop.exit319:                           ; preds = %archx_str_drop.exit308, %do_free.i316
  %long.i322 = icmp ult i64 %blen.i1101, 13
  %tag.i325 = and i64 %bw1.i1100, 1
  %owned.not.i326 = icmp eq i64 %tag.i325, 0
  %or.cond2092 = select i1 %long.i322, i1 true, i1 %owned.not.i326
  br i1 %or.cond2092, label %if.merge.4, label %do_free.i327

do_free.i327:                                     ; preds = %archx_str_drop.exit319
  %raw.i328 = and i64 %bw1.i1100, -2
  %ptr.i329 = inttoptr i64 %raw.i328 to ptr
  call void @free(ptr %ptr.i329)
  br label %if.merge.4

if.merge.4:                                       ; preds = %do_free.i327, %archx_str_drop.exit319, %archx_fn_14_enums_matching_7_find_gt.exit1678
  %t73 = extractvalue { i1, i64 } %common.ret.op.i1674, 0
  br i1 %t73, label %stropt.some.7, label %build.i1288.thread2238

stropt.some.7:                                    ; preds = %if.merge.4
  %t75 = extractvalue { i1, i64 } %common.ret.op.i1674, 1
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i1809)
  %n32.i1810 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i1809, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t75)
  %len.i1811 = sext i32 %n32.i1810 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i1808)
  %z.i.i1812 = icmp slt i32 %n32.i1810, 1
  br i1 %z.i.i1812, label %stropt.done.8, label %chk_sso.i.i1813

oom.i.i1828:                                      ; preds = %alloc_heap.i.i1815
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i1813:                                  ; preds = %stropt.some.7
  %short.i.i1814 = icmp ult i32 %n32.i1810, 13
  br i1 %short.i.i1814, label %pack_sso.i.i1829, label %alloc_heap.i.i1815

pack_sso.i.i1829:                                 ; preds = %chk_sso.i.i1813
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i1808, i8 0, i64 16, i1 false)
  store i32 %n32.i1810, ptr %sso.i.i1808, align 8
  %sso.i.i1808.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1808, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i1808.4.sroa_idx, ptr nonnull align 8 %buf.i1809, i64 %len.i1811, i1 false)
  %sso.i.i1808.0.sso.i.i1808.0.sso.i.i1808.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1831 = load i64, ptr %sso.i.i1808, align 8
  %sso.i.i1808.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i1808, i64 8
  %sso.i.i1808.8.sso.i.i1808.8.sso.i.i1808.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1833 = load i64, ptr %sso.i.i1808.8.sroa_idx, align 8
  %ss0.i.i1834 = insertvalue %ArchxStr poison, i64 %sso.i.i1808.0.sso.i.i1808.0.sso.i.i1808.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i1831, 0
  %ss1.i.i1835 = insertvalue %ArchxStr %ss0.i.i1834, i64 %sso.i.i1808.8.sso.i.i1808.8.sso.i.i1808.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i1833, 1
  br label %stropt.done.8

alloc_heap.i.i1815:                               ; preds = %chk_sso.i.i1813
  %hp.i.i1816 = call noalias align 16 ptr @malloc(i64 %len.i1811)
  %hnull.i.i1817 = icmp eq ptr %hp.i.i1816, null
  br i1 %hnull.i.i1817, label %oom.i.i1828, label %copy_long.i.i1818

copy_long.i.i1818:                                ; preds = %alloc_heap.i.i1815
  %hp_i.i.i1819 = ptrtoint ptr %hp.i.i1816 to i64
  %htagged.i.i1820 = or disjoint i64 %hp_i.i.i1819, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i1816, ptr nonnull align 8 %buf.i1809, i64 %len.i1811, i1 false)
  %pref32.i.i1821 = load i32, ptr %hp.i.i1816, align 16
  %pref64.i.i1822 = zext i32 %pref32.i.i1821 to i64
  %pref_sh.i.i1823 = shl nuw i64 %pref64.i.i1822, 32
  %w0_out.i.i1824 = or disjoint i64 %pref_sh.i.i1823, %len.i1811
  %ls0.i.i1825 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1824, 0
  %ls1.i.i1826 = insertvalue %ArchxStr %ls0.i.i1825, i64 %htagged.i.i1820, 1
  br label %stropt.done.8

stropt.done.8:                                    ; preds = %copy_long.i.i1818, %pack_sso.i.i1829, %stropt.some.7
  %common.ret.op.i.i1827 = phi %ArchxStr [ %ss1.i.i1835, %pack_sso.i.i1829 ], [ %ls1.i.i1826, %copy_long.i.i1818 ], [ zeroinitializer, %stropt.some.7 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i1808)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i1809)
  %t76.fca.0.extract = extractvalue %ArchxStr %common.ret.op.i.i1827, 0
  %t76.fca.1.extract = extractvalue %ArchxStr %common.ret.op.i.i1827, 1
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1271)
  call void @llvm.lifetime.start.p0(i64 4, ptr nonnull %out_sso.i1272.sroa.6.sroa.5)
  %blen.i1273 = and i64 %t76.fca.0.extract, 4294967295
  %bz.i1275 = icmp eq i64 %blen.i1273, 0
  br i1 %bz.i1275, label %archx_str_concat.exit1321, label %calc_tot.i1276

calc_tot.i1276:                                   ; preds = %stropt.done.8
  %tot.i1277 = add nuw nsw i64 %blen.i1273, 8
  %too_big.i1278 = icmp ugt i64 %blen.i1273, 2147483639
  br i1 %too_big.i1278, label %oom.i1305, label %mat_a.i1279

build.i1288.thread2238:                           ; preds = %if.merge.4
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i1271)
  call void @llvm.lifetime.start.p0(i64 4, ptr nonnull %out_sso.i1272.sroa.6.sroa.5)
  store i32 1701736270, ptr %btmp.i1271, align 4
  %btmp4.i13182245 = getelementptr inbounds i8, ptr %btmp.i1271, i64 4
  store i64 0, ptr %btmp4.i13182245, align 4
  br label %build_sso.i1306

oom.i1305:                                        ; preds = %alloc_heap.i1291, %calc_tot.i1276
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i1279:                                      ; preds = %calc_tot.i1276
  %bshort.i1284 = icmp ult i64 %blen.i1273, 13
  br i1 %bshort.i1284, label %build.i1288, label %build.i1288.thread

build.i1288.thread:                               ; preds = %mat_a.i1279
  %braw.i1286 = and i64 %t76.fca.1.extract, -4
  %blptr.i1287 = inttoptr i64 %braw.i1286 to ptr
  br label %alloc_heap.i1291

build.i1288:                                      ; preds = %mat_a.i1279
  %bp4.i1316 = lshr i64 %t76.fca.0.extract, 32
  %bp4_32.i1317 = trunc i64 %bp4.i1316 to i32
  store i32 %bp4_32.i1317, ptr %btmp.i1271, align 4
  %btmp4.i1318 = getelementptr inbounds i8, ptr %btmp.i1271, i64 4
  store i64 %t76.fca.1.extract, ptr %btmp4.i1318, align 4
  %fits_sso.i1290 = icmp ult i64 %blen.i1273, 5
  br i1 %fits_sso.i1290, label %build_sso.i1306, label %alloc_heap.i1291

build_sso.i1306:                                  ; preds = %build.i1288.thread2238, %build.i1288
  %tot.i1277203020372249 = phi i64 [ 12, %build.i1288.thread2238 ], [ %tot.i1277, %build.i1288 ]
  %stropt.res.74.sroa.3.02019202820392248 = phi i64 [ 0, %build.i1288.thread2238 ], [ %t76.fca.1.extract, %build.i1288 ]
  %blen.i12732020202720422247 = phi i64 [ 4, %build.i1288.thread2238 ], [ %blen.i1273, %build.i1288 ]
  store i32 0, ptr %out_sso.i1272.sroa.6.sroa.5, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %out_sso.i1272.sroa.6.sroa.5, ptr nonnull align 4 %btmp.i1271, i64 %blen.i12732020202720422247, i1 false)
  %out_sso.i1272.sroa.0.sroa.0.0.insert.insert = or disjoint i64 %tot.i1277203020372249, 8319108853555789824
  %out_sso.i1272.sroa.6.sroa.5.0.out_sso.i1272.sroa.6.sroa.5.0.out_sso.i1272.sroa.6.sroa.5.0.out_sso.i1272.sroa.6.sroa.5.0.out_sso.i1272.sroa.6.8.rw1.i1312 = load i32, ptr %out_sso.i1272.sroa.6.sroa.5, align 4
  %out_sso.i1272.sroa.6.sroa.5.0.insert.ext = zext i32 %out_sso.i1272.sroa.6.sroa.5.0.out_sso.i1272.sroa.6.sroa.5.0.out_sso.i1272.sroa.6.sroa.5.0.out_sso.i1272.sroa.6.sroa.5.0.out_sso.i1272.sroa.6.8.rw1.i1312 to i64
  %out_sso.i1272.sroa.6.sroa.5.0.insert.shift = shl nuw i64 %out_sso.i1272.sroa.6.sroa.5.0.insert.ext, 32
  %out_sso.i1272.sroa.6.sroa.0.0.insert.insert = or disjoint i64 %out_sso.i1272.sroa.6.sroa.5.0.insert.shift, 1030188649
  %rs0.i1313 = insertvalue %ArchxStr poison, i64 %out_sso.i1272.sroa.0.sroa.0.0.insert.insert, 0
  %rs1.i1314 = insertvalue %ArchxStr %rs0.i1313, i64 %out_sso.i1272.sroa.6.sroa.0.0.insert.insert, 1
  br label %archx_str_concat.exit1321

alloc_heap.i1291:                                 ; preds = %build.i1288.thread, %build.i1288
  %bptr.i12892237 = phi ptr [ %blptr.i1287, %build.i1288.thread ], [ %btmp.i1271, %build.i1288 ]
  %hp.i1292 = call noalias align 16 ptr @malloc(i64 %tot.i1277)
  %hnull.i1293 = icmp eq ptr %hp.i1292, null
  br i1 %hnull.i1293, label %oom.i1305, label %copy_long.i1294

copy_long.i1294:                                  ; preds = %alloc_heap.i1291
  %hp_i.i1295 = ptrtoint ptr %hp.i1292 to i64
  %htagged.i1296 = or disjoint i64 %hp_i.i1295, 1
  store i32 1936943469, ptr %hp.i1292, align 16
  %atmp.i1270.sroa.5.0.hp.i1292.sroa_idx = getelementptr inbounds i8, ptr %hp.i1292, i64 4
  store i32 1030188649, ptr %atmp.i1270.sroa.5.0.hp.i1292.sroa_idx, align 4
  %dst_b.i1297 = getelementptr inbounds i8, ptr %hp.i1292, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %dst_b.i1297, ptr nonnull align 1 %bptr.i12892237, i64 %blen.i1273, i1 false)
  %w0_out.i1301 = or disjoint i64 %tot.i1277, 8319108853555789824
  %ls0.i1302 = insertvalue %ArchxStr poison, i64 %w0_out.i1301, 0
  %ls1.i1303 = insertvalue %ArchxStr %ls0.i1302, i64 %htagged.i1296, 1
  br label %archx_str_concat.exit1321

archx_str_concat.exit1321:                        ; preds = %stropt.done.8, %build_sso.i1306, %copy_long.i1294
  %blen.i12732021 = phi i64 [ %blen.i12732020202720422247, %build_sso.i1306 ], [ %blen.i1273, %copy_long.i1294 ], [ 0, %stropt.done.8 ]
  %stropt.res.74.sroa.3.02018 = phi i64 [ %stropt.res.74.sroa.3.02019202820392248, %build_sso.i1306 ], [ %t76.fca.1.extract, %copy_long.i1294 ], [ %t76.fca.1.extract, %stropt.done.8 ]
  %common.ret.op.i1304 = phi %ArchxStr [ %rs1.i1314, %build_sso.i1306 ], [ %ls1.i1303, %copy_long.i1294 ], [ { i64 8319108853555789832, i64 1030188649 }, %stropt.done.8 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i1271)
  call void @llvm.lifetime.end.p0(i64 4, ptr nonnull %out_sso.i1272.sroa.6.sroa.5)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1838)
  %w0.i1839 = extractvalue %ArchxStr %common.ret.op.i1304, 0
  %w1.i1840 = extractvalue %ArchxStr %common.ret.op.i1304, 1
  %len.i1841 = and i64 %w0.i1839, 4294967295
  %short.i1842 = icmp ult i64 %len.i1841, 13
  br i1 %short.i1842, label %emit.i1863, label %emit.thread.i1843

emit.thread.i1843:                                ; preds = %archx_str_concat.exit1321
  %raw.i1844 = and i64 %w1.i1840, -4
  %lptr.i1845 = inttoptr i64 %raw.i1844 to ptr
  br label %chk_nul.i1846

emit.i1863:                                       ; preds = %archx_str_concat.exit1321
  %p4.i1864 = lshr i64 %w0.i1839, 32
  %p4_32.i1865 = trunc i64 %p4.i1864 to i32
  store i32 %p4_32.i1865, ptr %tmp.i1838, align 4
  %tmp4.i1866 = getelementptr inbounds i8, ptr %tmp.i1838, i64 4
  store i64 %w1.i1840, ptr %tmp4.i1866, align 4
  %pos.not.i1867 = icmp eq i64 %len.i1841, 0
  br i1 %pos.not.i1867, label %do_nl.i1858, label %chk_nul.i1846

chk_nul.i1846:                                    ; preds = %emit.i1863, %emit.thread.i1843
  %data3.i1847 = phi ptr [ %lptr.i1845, %emit.thread.i1843 ], [ %tmp.i1838, %emit.i1863 ]
  %nul.i1848 = call ptr @memchr(ptr nonnull %data3.i1847, i32 0, i64 %len.i1841)
  %has_nul.not.i1849 = icmp eq ptr %nul.i1848, null
  br i1 %has_nul.not.i1849, label %fast_printf.i1860, label %byte_loop.i1850

fast_printf.i1860:                                ; preds = %chk_nul.i1846
  %len32.i1861 = trunc i64 %w0.i1839 to i32
  %np.i1862 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1861, ptr nonnull %data3.i1847)
  br label %archx_str_print.exit1868

byte_loop.i1850:                                  ; preds = %chk_nul.i1846, %byte_loop.i1850
  %bi.i1851 = phi i64 [ %bnext.i1856, %byte_loop.i1850 ], [ 0, %chk_nul.i1846 ]
  %bp.i1852 = getelementptr inbounds i8, ptr %data3.i1847, i64 %bi.i1851
  %ch8.i1853 = load i8, ptr %bp.i1852, align 1
  %ch32.i1854 = zext i8 %ch8.i1853 to i32
  %pc.i1855 = call i32 @putchar(i32 %ch32.i1854)
  %bnext.i1856 = add nuw nsw i64 %bi.i1851, 1
  %exitcond.not.i1857 = icmp eq i64 %bnext.i1856, %len.i1841
  br i1 %exitcond.not.i1857, label %do_nl.i1858, label %byte_loop.i1850

do_nl.i1858:                                      ; preds = %byte_loop.i1850, %emit.i1863
  %nc.i1859 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1868

archx_str_print.exit1868:                         ; preds = %fast_printf.i1860, %do_nl.i1858
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1838)
  %tag.i336 = and i64 %w1.i1840, 1
  %owned.not.i337 = icmp eq i64 %tag.i336, 0
  %or.cond2093 = select i1 %short.i1842, i1 true, i1 %owned.not.i337
  br i1 %or.cond2093, label %archx_str_drop.exit341, label %do_free.i338

do_free.i338:                                     ; preds = %archx_str_print.exit1868
  %raw.i339 = and i64 %w1.i1840, -2
  %ptr.i340 = inttoptr i64 %raw.i339 to ptr
  call void @free(ptr %ptr.i340)
  br label %archx_str_drop.exit341

archx_str_drop.exit341:                           ; preds = %archx_str_print.exit1868, %do_free.i338
  %long.i343 = icmp ult i64 %blen.i12732021, 13
  %tag.i345 = and i64 %stropt.res.74.sroa.3.02018, 1
  %owned.not.i346 = icmp eq i64 %tag.i345, 0
  %or.cond2094 = select i1 %long.i343, i1 true, i1 %owned.not.i346
  br i1 %or.cond2094, label %archx_str_drop.exit350, label %do_free.i347

do_free.i347:                                     ; preds = %archx_str_drop.exit341
  %raw.i348 = and i64 %stropt.res.74.sroa.3.02018, -2
  %ptr.i349 = inttoptr i64 %raw.i348 to ptr
  call void @free(ptr %ptr.i349)
  br label %archx_str_drop.exit350

archx_str_drop.exit350:                           ; preds = %archx_str_drop.exit341, %do_free.i347
  %t112 = call noalias align 16 dereferenceable_or_null(240) ptr @malloc(i64 240)
  %t113 = icmp eq ptr %t112, null
  br i1 %t113, label %alloc.oom.12, label %alloc.ok.11

alloc.oom.12:                                     ; preds = %archx_str_drop.exit350
  call fastcc void @archx_oom_fail()
  unreachable

alloc.ok.11:                                      ; preds = %archx_str_drop.exit350
  store i64 0, ptr %t112, align 16
  %t112.repack25 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 0, i32 1
  store i64 4615063718147915776, ptr %t112.repack25, align 8
  %t112.repack25.repack26 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 0, i32 1, i64 1
  %t115.repack29 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 1, i32 1
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(32) %t112.repack25.repack26, i8 0, i64 32, i1 false)
  store i64 4622945017495814144, ptr %t115.repack29, align 16
  %t115.repack29.repack30 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 1, i32 1, i64 1
  %t116 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 2
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(24) %t115.repack29.repack30, i8 0, i64 24, i1 false)
  store i64 1, ptr %t116, align 16
  %t116.repack33 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 2, i32 1
  store i64 4616189618054758400, ptr %t116.repack33, align 8
  %t116.repack33.repack34 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 2, i32 1, i64 1
  store i64 4616189618054758400, ptr %t116.repack33.repack34, align 16
  %t116.repack33.repack35 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 2, i32 1, i64 2
  %t117 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 3
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %t116.repack33.repack35, i8 0, i64 16, i1 false)
  store i64 1, ptr %t117, align 8
  %t117.repack37 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 3, i32 1
  store i64 4613937818241073152, ptr %t117.repack37, align 16
  %t117.repack37.repack38 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 3, i32 1, i64 1
  store i64 4617315517961601024, ptr %t117.repack37.repack38, align 8
  %t117.repack37.repack39 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 3, i32 1, i64 2
  %t118 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 4
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(16) %t117.repack37.repack39, i8 0, i64 16, i1 false)
  store i64 2, ptr %t118, align 16
  %t118.repack41 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 4, i32 1
  store i64 7453016942991900710, ptr %t118.repack41, align 8
  %t118.repack41.repack43 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 4, i32 1, i64 1
  store i64 ptrtoint (ptr @.str.1 to i64), ptr %t118.repack41.repack43, align 16
  %t118.repack41.repack45 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 4, i32 1, i64 2
  store i64 7, ptr %t118.repack41.repack45, align 8
  %t118.repack41.repack47 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 4, i32 1, i64 3
  store i64 9, ptr %t118.repack41.repack47, align 16
  %t119 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 5
  store i64 3, ptr %t119, align 8
  %t119.repack49 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 5, i32 1
  %btmp4.i.i = getelementptr inbounds i8, ptr %btmp.i.i, i64 4
  %btmp4.i191.i = getelementptr inbounds i8, ptr %btmp.i159.i, i64 4
  %btmp4.i291.i = getelementptr inbounds i8, ptr %btmp.i246.i, i64 4
  %btmp4.i241.i = getelementptr inbounds i8, ptr %btmp.i196.i, i64 4
  %atmp4.i331.i = getelementptr inbounds i8, ptr %atmp.i295.i, i64 4
  %out_sso8.i323.i = getelementptr inbounds i8, ptr %out_sso.i297.i, i64 8
  %sso_dst_a.i325.i = getelementptr inbounds i8, ptr %out_sso.i297.i, i64 4
  %atmp4.i393.i = getelementptr inbounds i8, ptr %atmp.i333.i, i64 4
  %btmp4.i389.i = getelementptr inbounds i8, ptr %btmp.i334.i, i64 4
  %out_sso8.i378.i = getelementptr inbounds i8, ptr %out_sso.i335.i, i64 8
  %sso_dst_a.i380.i = getelementptr inbounds i8, ptr %out_sso.i335.i, i64 4
  %atmp4.i449.i = getelementptr inbounds i8, ptr %atmp.i399.i, i64 4
  %out_sso8.i438.i = getelementptr inbounds i8, ptr %out_sso.i401.i, i64 8
  %sso_dst_a.i440.i = getelementptr inbounds i8, ptr %out_sso.i401.i, i64 4
  %atmp4.i513.i = getelementptr inbounds i8, ptr %atmp.i453.i, i64 4
  %btmp4.i509.i = getelementptr inbounds i8, ptr %btmp.i454.i, i64 4
  %out_sso8.i498.i = getelementptr inbounds i8, ptr %out_sso.i455.i, i64 8
  %sso_dst_a.i500.i = getelementptr inbounds i8, ptr %out_sso.i455.i, i64 4
  %tmp4.i1936 = getelementptr inbounds i8, ptr %tmp.i1908, i64 4
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(32) %t119.repack49, i8 0, i64 32, i1 false)
  %sso.i.i.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i.i, i64 4
  %sso.i.i.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i.i, i64 8
  %sso.i.i532.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i532.i, i64 4
  %sso.i.i532.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i532.i, i64 8
  %sso.i.i620.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i620.i, i64 4
  %sso.i.i620.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i620.i, i64 8
  %sso.i.i576.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i576.i, i64 4
  %sso.i.i576.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i576.i, i64 8
  %sso.i.i672.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i672.i, i64 4
  %sso.i.i672.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i672.i, i64 8
  %sso.i.i738.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i738.i, i64 4
  %sso.i.i738.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i738.i, i64 8
  br label %foreach.body.14

foreach.body.14:                                  ; preds = %alloc.ok.11, %archx_str_drop.exit361
  %var.sh.128.sroa.0.02162 = phi i64 [ 0, %alloc.ok.11 ], [ %t132.unpack, %archx_str_drop.exit361 ]
  %var.sh.128.sroa.5.02161 = phi i64 [ 0, %alloc.ok.11 ], [ %dst.sroa.2.0.i2052, %archx_str_drop.exit361 ]
  %var.sh.128.sroa.10.02160 = phi i64 [ 0, %alloc.ok.11 ], [ %dst.sroa.5.0.i2054, %archx_str_drop.exit361 ]
  %foreach.idx.127.02159 = phi i64 [ 0, %alloc.ok.11 ], [ %t138, %archx_str_drop.exit361 ]
  %t131 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 %foreach.idx.127.02159
  %t132.unpack = load i64, ptr %t131, align 8
  %t132.elt57 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 %foreach.idx.127.02159, i32 1
  %t132.unpack58.unpack = load i64, ptr %t132.elt57, align 8
  %t132.unpack58.elt60 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 %foreach.idx.127.02159, i32 1, i64 1
  %t132.unpack58.unpack61 = load i64, ptr %t132.unpack58.elt60, align 8
  %t132.unpack58.elt62 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 %foreach.idx.127.02159, i32 1, i64 2
  %t132.unpack58.unpack63 = load i64, ptr %t132.unpack58.elt62, align 8
  %t132.unpack58.elt64 = getelementptr inbounds %ArchxEnum_Shape, ptr %t112, i64 %foreach.idx.127.02159, i32 1, i64 3
  %t132.unpack58.unpack65 = load i64, ptr %t132.unpack58.elt64, align 8
  %cond.i = icmp eq i64 %var.sh.128.sroa.0.02162, 2
  br i1 %cond.i, label %v.2.i, label %archx_enum_drop_Shape.exit

v.2.i:                                            ; preds = %foreach.body.14
  %len.i.i = and i64 %var.sh.128.sroa.5.02161, 4294967295
  %long.i.i = icmp ult i64 %len.i.i, 13
  %tag.i.i = and i64 %var.sh.128.sroa.10.02160, 1
  %owned.not.i.i = icmp eq i64 %tag.i.i, 0
  %or.cond.i = select i1 %long.i.i, i1 true, i1 %owned.not.i.i
  br i1 %or.cond.i, label %archx_enum_drop_Shape.exit, label %do_free.i.i

do_free.i.i:                                      ; preds = %v.2.i
  %raw.i.i = and i64 %var.sh.128.sroa.10.02160, -2
  %ptr.i.i = inttoptr i64 %raw.i.i to ptr
  call void @free(ptr %ptr.i.i)
  br label %archx_enum_drop_Shape.exit

archx_enum_drop_Shape.exit:                       ; preds = %foreach.body.14, %v.2.i, %do_free.i.i
  %cond.i1871 = icmp eq i64 %t132.unpack, 2
  br i1 %cond.i1871, label %v.2.i1872, label %archx_enum_clone_Shape.exit

v.2.i1872:                                        ; preds = %archx_enum_drop_Shape.exit
  %t2.fca.0.insert.i = insertvalue %ArchxStr poison, i64 %t132.unpack58.unpack, 0
  %t2.fca.1.insert.i = insertvalue %ArchxStr %t2.fca.0.insert.i, i64 %t132.unpack58.unpack61, 1
  %len.i.i1873 = and i64 %t132.unpack58.unpack, 4294967295
  %long.i.i1874 = icmp ult i64 %len.i.i1873, 13
  %tag.i.i1875 = and i64 %t132.unpack58.unpack61, 3
  %owned.not.i.i1876 = icmp eq i64 %tag.i.i1875, 0
  %or.cond.i1877 = select i1 %long.i.i1874, i1 true, i1 %owned.not.i.i1876
  br i1 %or.cond.i1877, label %archx_enum_clone_Shape.exit.thread, label %dup_heap.i.i

dup_heap.i.i:                                     ; preds = %v.2.i1872
  %dst.i.i = call noalias align 16 ptr @malloc(i64 %len.i.i1873)
  %isnull.i.i = icmp eq ptr %dst.i.i, null
  br i1 %isnull.i.i, label %oom.i.i1879, label %copy.i.i

oom.i.i1879:                                      ; preds = %dup_heap.i.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i.i:                                         ; preds = %dup_heap.i.i
  %src_i.i.i = and i64 %t132.unpack58.unpack61, -4
  %src.i.i = inttoptr i64 %src_i.i.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i.i, ptr nonnull align 4 %src.i.i, i64 %len.i.i1873, i1 false)
  %dst_i.i.i = ptrtoint ptr %dst.i.i to i64
  %tagged.i.i = or disjoint i64 %dst_i.i.i, 1
  %out.i.i = insertvalue %ArchxStr %t2.fca.1.insert.i, i64 %tagged.i.i, 1
  br label %archx_enum_clone_Shape.exit.thread

archx_enum_clone_Shape.exit.thread:               ; preds = %v.2.i1872, %copy.i.i
  %common.ret.op.i.i1878 = phi %ArchxStr [ %out.i.i, %copy.i.i ], [ %t2.fca.1.insert.i, %v.2.i1872 ]
  %t3.fca.0.extract.i = extractvalue %ArchxStr %common.ret.op.i.i1878, 0
  %t3.fca.1.extract.i = extractvalue %ArchxStr %common.ret.op.i.i1878, 1
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i247.sroa.6.sroa.5.sroa.0.i)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i197.sroa.6.sroa.5.sroa.0.i)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i.sroa.6.sroa.5.sroa.0.i)
  %len.i.i.i = and i64 %t3.fca.0.extract.i, 4294967295
  %long.i.i.i = icmp ult i64 %len.i.i.i, 13
  %tag.i.i.i = and i64 %t3.fca.1.extract.i, 3
  %owned.not.i.i.i = icmp eq i64 %tag.i.i.i, 0
  %or.cond.i.i = select i1 %long.i.i.i, i1 true, i1 %owned.not.i.i.i
  br i1 %or.cond.i.i, label %archx_enum_clone_Shape.exit.thread.i, label %dup_heap.i.i.i

archx_enum_clone_Shape.exit:                      ; preds = %archx_enum_drop_Shape.exit
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i247.sroa.6.sroa.5.sroa.0.i)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i197.sroa.6.sroa.5.sroa.0.i)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i.sroa.6.sroa.5.sroa.0.i)
  switch i64 %t132.unpack, label %archx_enum_drop_Shape.exit828.i [
    i64 1, label %pat.enum.ok.8.i
    i64 0, label %pat.enum.ok.2.i
  ]

dup_heap.i.i.i:                                   ; preds = %archx_enum_clone_Shape.exit.thread
  %dst.i.i.i = call noalias align 16 ptr @malloc(i64 %len.i.i.i)
  %isnull.i.i.i = icmp eq ptr %dst.i.i.i, null
  br i1 %isnull.i.i.i, label %oom.i.i.i, label %copy.i.i.i

oom.i.i.i:                                        ; preds = %dup_heap.i.i.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i.i.i:                                       ; preds = %dup_heap.i.i.i
  %src_i.i.i.i = and i64 %t3.fca.1.extract.i, -4
  %src.i.i.i = inttoptr i64 %src_i.i.i.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i.i.i, ptr nonnull align 4 %src.i.i.i, i64 %len.i.i.i, i1 false)
  %dst_i.i.i.i = ptrtoint ptr %dst.i.i.i to i64
  %tagged.i.i.i = or disjoint i64 %dst_i.i.i.i, 1
  %out.i.i.i = insertvalue %ArchxStr %common.ret.op.i.i1878, i64 %tagged.i.i.i, 1
  %.pre = extractvalue %ArchxStr %common.ret.op.i.i1878, 0
  %.pre2215 = and i64 %.pre, 4294967295
  br label %archx_enum_clone_Shape.exit.thread.i

archx_enum_clone_Shape.exit.thread.i:             ; preds = %copy.i.i.i, %archx_enum_clone_Shape.exit.thread
  %tag.i668.i.pre-phi = phi i64 [ 1, %copy.i.i.i ], [ %tag.i.i.i, %archx_enum_clone_Shape.exit.thread ]
  %len.i664.i.pre-phi = phi i64 [ %.pre2215, %copy.i.i.i ], [ %len.i.i.i, %archx_enum_clone_Shape.exit.thread ]
  %t3.fca.1.extract.i.i.pre-phi = phi i64 [ %tagged.i.i.i, %copy.i.i.i ], [ %t3.fca.1.extract.i, %archx_enum_clone_Shape.exit.thread ]
  %t3.fca.0.extract.i.i.pre-phi = phi i64 [ %.pre, %copy.i.i.i ], [ %t3.fca.0.extract.i, %archx_enum_clone_Shape.exit.thread ]
  %common.ret.op.i.i.i = phi %ArchxStr [ %out.i.i.i, %copy.i.i.i ], [ %common.ret.op.i.i1878, %archx_enum_clone_Shape.exit.thread ]
  %long.i665.i = icmp ult i64 %len.i664.i.pre-phi, 13
  %owned.not.i669.i = icmp eq i64 %tag.i668.i.pre-phi, 0
  %or.cond863.i = select i1 %long.i665.i, i1 true, i1 %owned.not.i669.i
  br i1 %or.cond863.i, label %archx_str_clone.exit.i1907, label %dup_heap.i.i1898

pat.enum.ok.2.i:                                  ; preds = %archx_enum_clone_Shape.exit
  %0 = bitcast i64 %t132.unpack58.unpack to double
  %t10.i = fcmp ult double %0, 1.000000e+01
  br i1 %t10.i, label %pat.enum.ok.6.i, label %match.body.3.i

match.body.3.i:                                   ; preds = %pat.enum.ok.2.i
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %buf.i.i)
  %len.i519.i = call fastcc i64 @archx_fmt_float_buf(double %0, ptr nonnull %buf.i.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i.i)
  %z.i.i.i = icmp slt i64 %len.i519.i, 1
  br i1 %z.i.i.i, label %archx_str_from_float.exit.i, label %chk_big.i.i.i

chk_big.i.i.i:                                    ; preds = %match.body.3.i
  %big.i.i.i = icmp ugt i64 %len.i519.i, 2147483647
  br i1 %big.i.i.i, label %oom.i.i521.i, label %chk_sso.i.i.i

oom.i.i521.i:                                     ; preds = %alloc_heap.i.i.i, %chk_big.i.i.i
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i.i:                                    ; preds = %chk_big.i.i.i
  %short.i.i.i = icmp ult i64 %len.i519.i, 13
  br i1 %short.i.i.i, label %pack_sso.i.i.i, label %alloc_heap.i.i.i

pack_sso.i.i.i:                                   ; preds = %chk_sso.i.i.i
  %len32.i.i.i = trunc i64 %len.i519.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i.i, ptr %sso.i.i.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.i.4.sroa_idx, ptr nonnull align 8 %buf.i.i, i64 %len.i519.i, i1 false)
  %sso.i.i.i.0.sso.i.i.i.0.sso.i.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i = load i64, ptr %sso.i.i.i, align 8
  %sso.i.i.i.8.sso.i.i.i.8.sso.i.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i = load i64, ptr %sso.i.i.i.8.sroa_idx, align 8
  %ss0.i.i.i = insertvalue %ArchxStr poison, i64 %sso.i.i.i.0.sso.i.i.i.0.sso.i.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i.i, 0
  %ss1.i.i.i = insertvalue %ArchxStr %ss0.i.i.i, i64 %sso.i.i.i.8.sso.i.i.i.8.sso.i.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i.i, 1
  br label %archx_str_from_float.exit.i

alloc_heap.i.i.i:                                 ; preds = %chk_sso.i.i.i
  %hp.i.i.i = call noalias align 16 ptr @malloc(i64 %len.i519.i)
  %hnull.i.i.i = icmp eq ptr %hp.i.i.i, null
  br i1 %hnull.i.i.i, label %oom.i.i521.i, label %copy_long.i.i.i

copy_long.i.i.i:                                  ; preds = %alloc_heap.i.i.i
  %hp_i.i.i.i = ptrtoint ptr %hp.i.i.i to i64
  %htagged.i.i.i = or disjoint i64 %hp_i.i.i.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i.i, ptr nonnull align 8 %buf.i.i, i64 %len.i519.i, i1 false)
  %pref32.i.i.i = load i32, ptr %hp.i.i.i, align 16
  %pref64.i.i.i = zext i32 %pref32.i.i.i to i64
  %pref_sh.i.i.i = shl nuw i64 %pref64.i.i.i, 32
  %w0_out.i.i.i = or disjoint i64 %pref_sh.i.i.i, %len.i519.i
  %ls0.i.i.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i.i, 0
  %ls1.i.i.i = insertvalue %ArchxStr %ls0.i.i.i, i64 %htagged.i.i.i, 1
  br label %archx_str_from_float.exit.i

archx_str_from_float.exit.i:                      ; preds = %copy_long.i.i.i, %pack_sso.i.i.i, %match.body.3.i
  %common.ret.op.i.i520.i = phi %ArchxStr [ %ss1.i.i.i, %pack_sso.i.i.i ], [ %ls1.i.i.i, %copy_long.i.i.i ], [ zeroinitializer, %match.body.3.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i.i)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %buf.i.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i.i)
  %bw0.i.i = extractvalue %ArchxStr %common.ret.op.i.i520.i, 0
  %bw1.i.i = extractvalue %ArchxStr %common.ret.op.i.i520.i, 1
  %blen.i.i = and i64 %bw0.i.i, 4294967295
  %bz.i.i = icmp eq i64 %blen.i.i, 0
  br i1 %bz.i.i, label %archx_str_concat.exit.thread.i, label %calc_tot.i.i

archx_str_concat.exit.thread.i:                   ; preds = %archx_str_from_float.exit.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

calc_tot.i.i:                                     ; preds = %archx_str_from_float.exit.i
  %tot.i.i = add nuw nsw i64 %blen.i.i, 13
  %too_big.i.i = icmp ugt i64 %blen.i.i, 2147483634
  br i1 %too_big.i.i, label %oom.i.i1896, label %mat_a.i.i

oom.i.i1896:                                      ; preds = %build.i.i, %calc_tot.i.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i.i:                                        ; preds = %calc_tot.i.i
  %bshort.i.i = icmp ult i64 %blen.i.i, 13
  br i1 %bshort.i.i, label %mat_b_short.i.i, label %mat_b_long.i.i

mat_b_short.i.i:                                  ; preds = %mat_a.i.i
  %bp4.i.i = lshr i64 %bw0.i.i, 32
  %bp4_32.i.i = trunc i64 %bp4.i.i to i32
  store i32 %bp4_32.i.i, ptr %btmp.i.i, align 4
  store i64 %bw1.i.i, ptr %btmp4.i.i, align 4
  br label %build.i.i

mat_b_long.i.i:                                   ; preds = %mat_a.i.i
  %braw.i.i = and i64 %bw1.i.i, -4
  %blptr.i.i = inttoptr i64 %braw.i.i to ptr
  br label %build.i.i

build.i.i:                                        ; preds = %mat_b_long.i.i, %mat_b_short.i.i
  %bptr.i.i = phi ptr [ %btmp.i.i, %mat_b_short.i.i ], [ %blptr.i.i, %mat_b_long.i.i ]
  %hp.i.i1883 = call noalias align 16 ptr @malloc(i64 %tot.i.i)
  %hnull.i.i1884 = icmp eq ptr %hp.i.i1883, null
  br i1 %hnull.i.i1884, label %oom.i.i1896, label %archx_str_concat.exit.i

archx_str_concat.exit.i:                          ; preds = %build.i.i
  %hp_i.i.i1885 = ptrtoint ptr %hp.i.i1883 to i64
  %htagged.i.i1886 = or disjoint i64 %hp_i.i.i1885, 1
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(13) %hp.i.i1883, ptr noundef nonnull align 4 dereferenceable(13) @.str.0, i64 13, i1 false)
  %dst_b.i.i = getelementptr inbounds i8, ptr %hp.i.i1883, i64 13
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i.i, ptr nonnull align 1 %bptr.i.i, i64 %blen.i.i, i1 false)
  %w0_out.i.i1887 = or disjoint i64 %tot.i.i, 7454127449735954432
  %ls0.i.i1888 = insertvalue %ArchxStr poison, i64 %w0_out.i.i1887, 0
  %ls1.i.i1889 = insertvalue %ArchxStr %ls0.i.i1888, i64 %htagged.i.i1886, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i.i)
  %tag.i.i1890 = and i64 %bw1.i.i, 1
  %owned.not.i.i1891 = icmp eq i64 %tag.i.i1890, 0
  %or.cond.i1892 = select i1 %bshort.i.i, i1 true, i1 %owned.not.i.i1891
  br i1 %or.cond.i1892, label %archx_fn_14_enums_matching_14_describe_shape.exit, label %do_free.i.i1893

do_free.i.i1893:                                  ; preds = %archx_str_concat.exit.i
  %raw.i.i1894 = and i64 %bw1.i.i, -2
  %ptr.i.i1895 = inttoptr i64 %raw.i.i1894 to ptr
  call void @free(ptr %ptr.i.i1895)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

pat.enum.ok.6.i:                                  ; preds = %pat.enum.ok.2.i
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %buf.i533.i)
  %len.i534.i = call fastcc i64 @archx_fmt_float_buf(double %0, ptr nonnull %buf.i533.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i532.i)
  %z.i.i535.i = icmp slt i64 %len.i534.i, 1
  br i1 %z.i.i535.i, label %archx_str_from_float.exit562.i, label %chk_big.i.i536.i

chk_big.i.i536.i:                                 ; preds = %pat.enum.ok.6.i
  %big.i.i537.i = icmp ugt i64 %len.i534.i, 2147483647
  br i1 %big.i.i537.i, label %oom.i.i553.i, label %chk_sso.i.i538.i

oom.i.i553.i:                                     ; preds = %alloc_heap.i.i540.i, %chk_big.i.i536.i
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i538.i:                                 ; preds = %chk_big.i.i536.i
  %short.i.i539.i = icmp ult i64 %len.i534.i, 13
  br i1 %short.i.i539.i, label %pack_sso.i.i554.i, label %alloc_heap.i.i540.i

pack_sso.i.i554.i:                                ; preds = %chk_sso.i.i538.i
  %len32.i.i555.i = trunc i64 %len.i534.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i532.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i555.i, ptr %sso.i.i532.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i532.i.4.sroa_idx, ptr nonnull align 8 %buf.i533.i, i64 %len.i534.i, i1 false)
  %sso.i.i532.i.0.sso.i.i532.i.0.sso.i.i532.i.0.sso.i.i532.0.sso.i.i532.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i557.i = load i64, ptr %sso.i.i532.i, align 8
  %sso.i.i532.i.8.sso.i.i532.i.8.sso.i.i532.i.8.sso.i.i532.8.sso.i.i532.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i559.i = load i64, ptr %sso.i.i532.i.8.sroa_idx, align 8
  %ss0.i.i560.i = insertvalue %ArchxStr poison, i64 %sso.i.i532.i.0.sso.i.i532.i.0.sso.i.i532.i.0.sso.i.i532.0.sso.i.i532.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i557.i, 0
  %ss1.i.i561.i = insertvalue %ArchxStr %ss0.i.i560.i, i64 %sso.i.i532.i.8.sso.i.i532.i.8.sso.i.i532.i.8.sso.i.i532.8.sso.i.i532.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i559.i, 1
  br label %archx_str_from_float.exit562.i

alloc_heap.i.i540.i:                              ; preds = %chk_sso.i.i538.i
  %hp.i.i541.i = call noalias align 16 ptr @malloc(i64 %len.i534.i)
  %hnull.i.i542.i = icmp eq ptr %hp.i.i541.i, null
  br i1 %hnull.i.i542.i, label %oom.i.i553.i, label %copy_long.i.i543.i

copy_long.i.i543.i:                               ; preds = %alloc_heap.i.i540.i
  %hp_i.i.i544.i = ptrtoint ptr %hp.i.i541.i to i64
  %htagged.i.i545.i = or disjoint i64 %hp_i.i.i544.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i541.i, ptr nonnull align 8 %buf.i533.i, i64 %len.i534.i, i1 false)
  %pref32.i.i546.i = load i32, ptr %hp.i.i541.i, align 16
  %pref64.i.i547.i = zext i32 %pref32.i.i546.i to i64
  %pref_sh.i.i548.i = shl nuw i64 %pref64.i.i547.i, 32
  %w0_out.i.i549.i = or disjoint i64 %pref_sh.i.i548.i, %len.i534.i
  %ls0.i.i550.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i549.i, 0
  %ls1.i.i551.i = insertvalue %ArchxStr %ls0.i.i550.i, i64 %htagged.i.i545.i, 1
  br label %archx_str_from_float.exit562.i

archx_str_from_float.exit562.i:                   ; preds = %copy_long.i.i543.i, %pack_sso.i.i554.i, %pat.enum.ok.6.i
  %common.ret.op.i.i552.i = phi %ArchxStr [ %ss1.i.i561.i, %pack_sso.i.i554.i ], [ %ls1.i.i551.i, %copy_long.i.i543.i ], [ zeroinitializer, %pat.enum.ok.6.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i532.i)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %buf.i533.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i159.i)
  %bw0.i160.i = extractvalue %ArchxStr %common.ret.op.i.i552.i, 0
  %bw1.i161.i = extractvalue %ArchxStr %common.ret.op.i.i552.i, 1
  %blen.i162.i = and i64 %bw0.i160.i, 4294967295
  %bz.i163.i = icmp eq i64 %blen.i162.i, 0
  br i1 %bz.i163.i, label %archx_str_concat.exit194.thread.i, label %calc_tot.i164.i

archx_str_concat.exit194.thread.i:                ; preds = %archx_str_from_float.exit562.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i159.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

calc_tot.i164.i:                                  ; preds = %archx_str_from_float.exit562.i
  %tot.i165.i = add nuw nsw i64 %blen.i162.i, 7
  %too_big.i166.i = icmp ugt i64 %blen.i162.i, 2147483640
  br i1 %too_big.i166.i, label %oom.i187.i, label %mat_a.i167.i

oom.i187.i:                                       ; preds = %alloc_heap.i.i1897, %calc_tot.i164.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i167.i:                                     ; preds = %calc_tot.i164.i
  %bshort.i168.i = icmp ult i64 %blen.i162.i, 13
  br i1 %bshort.i168.i, label %build.i172.i, label %build.i172.thread.i

build.i172.thread.i:                              ; preds = %mat_a.i167.i
  %braw.i170.i = and i64 %bw1.i161.i, -4
  %blptr.i171.i = inttoptr i64 %braw.i170.i to ptr
  br label %alloc_heap.i.i1897

build.i172.i:                                     ; preds = %mat_a.i167.i
  %bp4.i189.i = lshr i64 %bw0.i160.i, 32
  %bp4_32.i190.i = trunc i64 %bp4.i189.i to i32
  store i32 %bp4_32.i190.i, ptr %btmp.i159.i, align 4
  store i64 %bw1.i161.i, ptr %btmp4.i191.i, align 4
  %fits_sso.i.i = icmp ult i64 %blen.i162.i, 6
  br i1 %fits_sso.i.i, label %archx_str_concat.exit194.thread895.i, label %alloc_heap.i.i1897

archx_str_concat.exit194.thread895.i:             ; preds = %build.i172.i
  store i40 0, ptr %out_sso.i.sroa.6.sroa.5.sroa.0.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i.sroa.6.sroa.5.sroa.0.i, ptr nonnull align 4 %btmp.i159.i, i64 %blen.i162.i, i1 false)
  %out_sso.i.sroa.6.sroa.5.sroa.0.i.0.out_sso.i.sroa.6.sroa.5.sroa.0.i.0.out_sso.i.sroa.6.sroa.5.sroa.0.i.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.8.rw1.i.i = load i40, ptr %out_sso.i.sroa.6.sroa.5.sroa.0.i, align 8
  %out_sso.i.sroa.6.sroa.5.0.insert.ext.i = zext i40 %out_sso.i.sroa.6.sroa.5.sroa.0.i.0.out_sso.i.sroa.6.sroa.5.sroa.0.i.0.out_sso.i.sroa.6.sroa.5.sroa.0.i.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.sroa.0.0.out_sso.i.sroa.6.sroa.5.0.out_sso.i.sroa.6.8.rw1.i.i to i64
  %out_sso.i.sroa.6.sroa.5.0.insert.shift.i = shl nuw i64 %out_sso.i.sroa.6.sroa.5.0.insert.ext.i, 24
  %out_sso.i.sroa.6.sroa.0.0.insert.insert.i = or disjoint i64 %out_sso.i.sroa.6.sroa.5.0.insert.shift.i, 3827052
  %out_sso.i.sroa.0.sroa.0.0.insert.insert.pn897.i = or disjoint i64 %tot.i165.i, 7165905831022559232
  %rs0.i.pn898.i = insertvalue %ArchxStr undef, i64 %out_sso.i.sroa.0.sroa.0.0.insert.insert.pn897.i, 0
  %common.ret.op.i186899.i = insertvalue %ArchxStr %rs0.i.pn898.i, i64 %out_sso.i.sroa.6.sroa.0.0.insert.insert.i, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i159.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

alloc_heap.i.i1897:                               ; preds = %build.i172.i, %build.i172.thread.i
  %bptr.i173894.i = phi ptr [ %blptr.i171.i, %build.i172.thread.i ], [ %btmp.i159.i, %build.i172.i ]
  %hp.i174.i = call noalias align 16 ptr @malloc(i64 %tot.i165.i)
  %hnull.i175.i = icmp eq ptr %hp.i174.i, null
  br i1 %hnull.i175.i, label %oom.i187.i, label %archx_str_concat.exit194.i

archx_str_concat.exit194.i:                       ; preds = %alloc_heap.i.i1897
  %hp_i.i177.i = ptrtoint ptr %hp.i174.i to i64
  %htagged.i178.i = or disjoint i64 %hp_i.i177.i, 1
  store i32 1668442467, ptr %hp.i174.i, align 16
  %atmp.i.sroa.5.0.hp.i174.sroa_idx.i = getelementptr inbounds i8, ptr %hp.i174.i, i64 4
  store i24 3827052, ptr %atmp.i.sroa.5.0.hp.i174.sroa_idx.i, align 4
  %dst_b.i179.i = getelementptr inbounds i8, ptr %hp.i174.i, i64 7
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i179.i, ptr nonnull align 1 %bptr.i173894.i, i64 %blen.i162.i, i1 false)
  %out_sso.i.sroa.0.sroa.0.0.insert.insert.pn.i = or disjoint i64 %tot.i165.i, 7165905831022559232
  %rs0.i.pn.i = insertvalue %ArchxStr undef, i64 %out_sso.i.sroa.0.sroa.0.0.insert.insert.pn.i, 0
  %common.ret.op.i186.i = insertvalue %ArchxStr %rs0.i.pn.i, i64 %htagged.i178.i, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i159.i)
  %tag.i65.i = and i64 %bw1.i161.i, 1
  %owned.not.i66.i = icmp eq i64 %tag.i65.i, 0
  %or.cond860.i = select i1 %bshort.i168.i, i1 true, i1 %owned.not.i66.i
  br i1 %or.cond860.i, label %archx_fn_14_enums_matching_14_describe_shape.exit, label %do_free.i67.i

do_free.i67.i:                                    ; preds = %archx_str_concat.exit194.i
  %raw.i68.i = and i64 %bw1.i161.i, -2
  %ptr.i69.i = inttoptr i64 %raw.i68.i to ptr
  call void @free(ptr %ptr.i69.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

pat.enum.ok.8.i:                                  ; preds = %archx_enum_clone_Shape.exit
  %1 = bitcast i64 %t132.unpack58.unpack to double
  %2 = bitcast i64 %t132.unpack58.unpack61 to double
  %t40.i1880 = fcmp oeq double %1, %2
  %t41.i1881 = fmul double %1, %2
  br i1 %t40.i1880, label %match.body.9.i, label %pat.enum.ok.12.i

match.body.9.i:                                   ; preds = %pat.enum.ok.8.i
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %buf.i577.i)
  %len.i578.i = call fastcc i64 @archx_fmt_float_buf(double %t41.i1881, ptr nonnull %buf.i577.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i576.i)
  %z.i.i579.i = icmp slt i64 %len.i578.i, 1
  br i1 %z.i.i579.i, label %archx_str_from_float.exit606.i, label %chk_big.i.i580.i

chk_big.i.i580.i:                                 ; preds = %match.body.9.i
  %big.i.i581.i = icmp ugt i64 %len.i578.i, 2147483647
  br i1 %big.i.i581.i, label %oom.i.i597.i, label %chk_sso.i.i582.i

oom.i.i597.i:                                     ; preds = %alloc_heap.i.i584.i, %chk_big.i.i580.i
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i582.i:                                 ; preds = %chk_big.i.i580.i
  %short.i.i583.i = icmp ult i64 %len.i578.i, 13
  br i1 %short.i.i583.i, label %pack_sso.i.i598.i, label %alloc_heap.i.i584.i

pack_sso.i.i598.i:                                ; preds = %chk_sso.i.i582.i
  %len32.i.i599.i = trunc i64 %len.i578.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i576.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i599.i, ptr %sso.i.i576.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i576.i.4.sroa_idx, ptr nonnull align 8 %buf.i577.i, i64 %len.i578.i, i1 false)
  %sso.i.i576.i.0.sso.i.i576.i.0.sso.i.i576.i.0.sso.i.i576.0.sso.i.i576.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i601.i = load i64, ptr %sso.i.i576.i, align 8
  %sso.i.i576.i.8.sso.i.i576.i.8.sso.i.i576.i.8.sso.i.i576.8.sso.i.i576.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i603.i = load i64, ptr %sso.i.i576.i.8.sroa_idx, align 8
  %ss0.i.i604.i = insertvalue %ArchxStr poison, i64 %sso.i.i576.i.0.sso.i.i576.i.0.sso.i.i576.i.0.sso.i.i576.0.sso.i.i576.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i601.i, 0
  %ss1.i.i605.i = insertvalue %ArchxStr %ss0.i.i604.i, i64 %sso.i.i576.i.8.sso.i.i576.i.8.sso.i.i576.i.8.sso.i.i576.8.sso.i.i576.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i603.i, 1
  br label %archx_str_from_float.exit606.i

alloc_heap.i.i584.i:                              ; preds = %chk_sso.i.i582.i
  %hp.i.i585.i = call noalias align 16 ptr @malloc(i64 %len.i578.i)
  %hnull.i.i586.i = icmp eq ptr %hp.i.i585.i, null
  br i1 %hnull.i.i586.i, label %oom.i.i597.i, label %copy_long.i.i587.i

copy_long.i.i587.i:                               ; preds = %alloc_heap.i.i584.i
  %hp_i.i.i588.i = ptrtoint ptr %hp.i.i585.i to i64
  %htagged.i.i589.i = or disjoint i64 %hp_i.i.i588.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i585.i, ptr nonnull align 8 %buf.i577.i, i64 %len.i578.i, i1 false)
  %pref32.i.i590.i = load i32, ptr %hp.i.i585.i, align 16
  %pref64.i.i591.i = zext i32 %pref32.i.i590.i to i64
  %pref_sh.i.i592.i = shl nuw i64 %pref64.i.i591.i, 32
  %w0_out.i.i593.i = or disjoint i64 %pref_sh.i.i592.i, %len.i578.i
  %ls0.i.i594.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i593.i, 0
  %ls1.i.i595.i = insertvalue %ArchxStr %ls0.i.i594.i, i64 %htagged.i.i589.i, 1
  br label %archx_str_from_float.exit606.i

archx_str_from_float.exit606.i:                   ; preds = %copy_long.i.i587.i, %pack_sso.i.i598.i, %match.body.9.i
  %common.ret.op.i.i596.i = phi %ArchxStr [ %ss1.i.i605.i, %pack_sso.i.i598.i ], [ %ls1.i.i595.i, %copy_long.i.i587.i ], [ zeroinitializer, %match.body.9.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i576.i)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %buf.i577.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i196.i)
  %bw0.i198.i = extractvalue %ArchxStr %common.ret.op.i.i596.i, 0
  %bw1.i199.i = extractvalue %ArchxStr %common.ret.op.i.i596.i, 1
  %blen.i200.i = and i64 %bw0.i198.i, 4294967295
  %bz.i201.i = icmp eq i64 %blen.i200.i, 0
  br i1 %bz.i201.i, label %archx_str_concat.exit244.thread.i, label %calc_tot.i202.i

archx_str_concat.exit244.thread.i:                ; preds = %archx_str_from_float.exit606.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i196.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

calc_tot.i202.i:                                  ; preds = %archx_str_from_float.exit606.i
  %tot.i203.i = add nuw nsw i64 %blen.i200.i, 7
  %too_big.i204.i = icmp ugt i64 %blen.i200.i, 2147483640
  br i1 %too_big.i204.i, label %oom.i228.i, label %mat_a.i205.i

oom.i228.i:                                       ; preds = %alloc_heap.i214.i, %calc_tot.i202.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i205.i:                                     ; preds = %calc_tot.i202.i
  %bshort.i207.i = icmp ult i64 %blen.i200.i, 13
  br i1 %bshort.i207.i, label %build.i211.i, label %build.i211.thread.i

build.i211.thread.i:                              ; preds = %mat_a.i205.i
  %braw.i209.i = and i64 %bw1.i199.i, -4
  %blptr.i210.i = inttoptr i64 %braw.i209.i to ptr
  br label %alloc_heap.i214.i

build.i211.i:                                     ; preds = %mat_a.i205.i
  %bp4.i239.i = lshr i64 %bw0.i198.i, 32
  %bp4_32.i240.i = trunc i64 %bp4.i239.i to i32
  store i32 %bp4_32.i240.i, ptr %btmp.i196.i, align 4
  store i64 %bw1.i199.i, ptr %btmp4.i241.i, align 4
  %fits_sso.i213.i = icmp ult i64 %blen.i200.i, 6
  br i1 %fits_sso.i213.i, label %archx_str_concat.exit244.thread906.i, label %alloc_heap.i214.i

archx_str_concat.exit244.thread906.i:             ; preds = %build.i211.i
  store i40 0, ptr %out_sso.i197.sroa.6.sroa.5.sroa.0.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i197.sroa.6.sroa.5.sroa.0.i, ptr nonnull align 4 %btmp.i196.i, i64 %blen.i200.i, i1 false)
  %out_sso.i197.sroa.6.sroa.5.sroa.0.i.0.out_sso.i197.sroa.6.sroa.5.sroa.0.i.0.out_sso.i197.sroa.6.sroa.5.sroa.0.i.0.out_sso.i197.sroa.6.sroa.5.sroa.0.0.out_sso.i197.sroa.6.sroa.5.sroa.0.0.out_sso.i197.sroa.6.sroa.5.sroa.0.0.out_sso.i197.sroa.6.sroa.5.0.out_sso.i197.sroa.6.8.rw1.i235.i = load i40, ptr %out_sso.i197.sroa.6.sroa.5.sroa.0.i, align 8
  %out_sso.i197.sroa.6.sroa.5.0.insert.ext.i = zext i40 %out_sso.i197.sroa.6.sroa.5.sroa.0.i.0.out_sso.i197.sroa.6.sroa.5.sroa.0.i.0.out_sso.i197.sroa.6.sroa.5.sroa.0.i.0.out_sso.i197.sroa.6.sroa.5.sroa.0.0.out_sso.i197.sroa.6.sroa.5.sroa.0.0.out_sso.i197.sroa.6.sroa.5.sroa.0.0.out_sso.i197.sroa.6.sroa.5.0.out_sso.i197.sroa.6.8.rw1.i235.i to i64
  %out_sso.i197.sroa.6.sroa.5.0.insert.shift.i = shl nuw i64 %out_sso.i197.sroa.6.sroa.5.0.insert.ext.i, 24
  %out_sso.i197.sroa.6.sroa.0.0.insert.insert.i = or disjoint i64 %out_sso.i197.sroa.6.sroa.5.0.insert.shift.i, 3827058
  %out_sso.i197.sroa.0.sroa.0.0.insert.insert.pn908.i = or disjoint i64 %tot.i203.i, 7022643932689334272
  %rs0.i236.pn909.i = insertvalue %ArchxStr undef, i64 %out_sso.i197.sroa.0.sroa.0.0.insert.insert.pn908.i, 0
  %common.ret.op.i227910.i = insertvalue %ArchxStr %rs0.i236.pn909.i, i64 %out_sso.i197.sroa.6.sroa.0.0.insert.insert.i, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i196.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

alloc_heap.i214.i:                                ; preds = %build.i211.i, %build.i211.thread.i
  %bptr.i212905.i = phi ptr [ %blptr.i210.i, %build.i211.thread.i ], [ %btmp.i196.i, %build.i211.i ]
  %hp.i215.i = call noalias align 16 ptr @malloc(i64 %tot.i203.i)
  %hnull.i216.i = icmp eq ptr %hp.i215.i, null
  br i1 %hnull.i216.i, label %oom.i228.i, label %archx_str_concat.exit244.i

archx_str_concat.exit244.i:                       ; preds = %alloc_heap.i214.i
  %hp_i.i218.i = ptrtoint ptr %hp.i215.i to i64
  %htagged.i219.i = or disjoint i64 %hp_i.i218.i, 1
  store i32 1635086707, ptr %hp.i215.i, align 16
  %atmp.i195.sroa.5.0.hp.i215.sroa_idx.i = getelementptr inbounds i8, ptr %hp.i215.i, i64 4
  store i24 3827058, ptr %atmp.i195.sroa.5.0.hp.i215.sroa_idx.i, align 4
  %dst_b.i220.i = getelementptr inbounds i8, ptr %hp.i215.i, i64 7
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i220.i, ptr nonnull align 1 %bptr.i212905.i, i64 %blen.i200.i, i1 false)
  %out_sso.i197.sroa.0.sroa.0.0.insert.insert.pn.i = or disjoint i64 %tot.i203.i, 7022643932689334272
  %rs0.i236.pn.i = insertvalue %ArchxStr undef, i64 %out_sso.i197.sroa.0.sroa.0.0.insert.insert.pn.i, 0
  %common.ret.op.i227.i = insertvalue %ArchxStr %rs0.i236.pn.i, i64 %htagged.i219.i, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i196.i)
  %tag.i76.i = and i64 %bw1.i199.i, 1
  %owned.not.i77.i = icmp eq i64 %tag.i76.i, 0
  %or.cond861.i = select i1 %bshort.i207.i, i1 true, i1 %owned.not.i77.i
  br i1 %or.cond861.i, label %archx_fn_14_enums_matching_14_describe_shape.exit, label %do_free.i78.i

do_free.i78.i:                                    ; preds = %archx_str_concat.exit244.i
  %raw.i79.i = and i64 %bw1.i199.i, -2
  %ptr.i80.i = inttoptr i64 %raw.i79.i to ptr
  call void @free(ptr %ptr.i80.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

pat.enum.ok.12.i:                                 ; preds = %pat.enum.ok.8.i
  call void @llvm.lifetime.start.p0(i64 64, ptr nonnull %buf.i621.i)
  %len.i622.i = call fastcc i64 @archx_fmt_float_buf(double %t41.i1881, ptr nonnull %buf.i621.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i620.i)
  %z.i.i623.i = icmp slt i64 %len.i622.i, 1
  br i1 %z.i.i623.i, label %archx_str_from_float.exit650.i, label %chk_big.i.i624.i

chk_big.i.i624.i:                                 ; preds = %pat.enum.ok.12.i
  %big.i.i625.i = icmp ugt i64 %len.i622.i, 2147483647
  br i1 %big.i.i625.i, label %oom.i.i641.i, label %chk_sso.i.i626.i

oom.i.i641.i:                                     ; preds = %alloc_heap.i.i628.i, %chk_big.i.i624.i
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i626.i:                                 ; preds = %chk_big.i.i624.i
  %short.i.i627.i = icmp ult i64 %len.i622.i, 13
  br i1 %short.i.i627.i, label %pack_sso.i.i642.i, label %alloc_heap.i.i628.i

pack_sso.i.i642.i:                                ; preds = %chk_sso.i.i626.i
  %len32.i.i643.i = trunc i64 %len.i622.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i620.i, i8 0, i64 16, i1 false)
  store i32 %len32.i.i643.i, ptr %sso.i.i620.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i620.i.4.sroa_idx, ptr nonnull align 8 %buf.i621.i, i64 %len.i622.i, i1 false)
  %sso.i.i620.i.0.sso.i.i620.i.0.sso.i.i620.i.0.sso.i.i620.0.sso.i.i620.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i645.i = load i64, ptr %sso.i.i620.i, align 8
  %sso.i.i620.i.8.sso.i.i620.i.8.sso.i.i620.i.8.sso.i.i620.8.sso.i.i620.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i647.i = load i64, ptr %sso.i.i620.i.8.sroa_idx, align 8
  %ss0.i.i648.i = insertvalue %ArchxStr poison, i64 %sso.i.i620.i.0.sso.i.i620.i.0.sso.i.i620.i.0.sso.i.i620.0.sso.i.i620.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i645.i, 0
  %ss1.i.i649.i = insertvalue %ArchxStr %ss0.i.i648.i, i64 %sso.i.i620.i.8.sso.i.i620.i.8.sso.i.i620.i.8.sso.i.i620.8.sso.i.i620.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i647.i, 1
  br label %archx_str_from_float.exit650.i

alloc_heap.i.i628.i:                              ; preds = %chk_sso.i.i626.i
  %hp.i.i629.i = call noalias align 16 ptr @malloc(i64 %len.i622.i)
  %hnull.i.i630.i = icmp eq ptr %hp.i.i629.i, null
  br i1 %hnull.i.i630.i, label %oom.i.i641.i, label %copy_long.i.i631.i

copy_long.i.i631.i:                               ; preds = %alloc_heap.i.i628.i
  %hp_i.i.i632.i = ptrtoint ptr %hp.i.i629.i to i64
  %htagged.i.i633.i = or disjoint i64 %hp_i.i.i632.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i629.i, ptr nonnull align 8 %buf.i621.i, i64 %len.i622.i, i1 false)
  %pref32.i.i634.i = load i32, ptr %hp.i.i629.i, align 16
  %pref64.i.i635.i = zext i32 %pref32.i.i634.i to i64
  %pref_sh.i.i636.i = shl nuw i64 %pref64.i.i635.i, 32
  %w0_out.i.i637.i = or disjoint i64 %pref_sh.i.i636.i, %len.i622.i
  %ls0.i.i638.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i637.i, 0
  %ls1.i.i639.i = insertvalue %ArchxStr %ls0.i.i638.i, i64 %htagged.i.i633.i, 1
  br label %archx_str_from_float.exit650.i

archx_str_from_float.exit650.i:                   ; preds = %copy_long.i.i631.i, %pack_sso.i.i642.i, %pat.enum.ok.12.i
  %common.ret.op.i.i640.i = phi %ArchxStr [ %ss1.i.i649.i, %pack_sso.i.i642.i ], [ %ls1.i.i639.i, %copy_long.i.i631.i ], [ zeroinitializer, %pat.enum.ok.12.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i620.i)
  call void @llvm.lifetime.end.p0(i64 64, ptr nonnull %buf.i621.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i246.i)
  %bw0.i248.i = extractvalue %ArchxStr %common.ret.op.i.i640.i, 0
  %bw1.i249.i = extractvalue %ArchxStr %common.ret.op.i.i640.i, 1
  %blen.i250.i = and i64 %bw0.i248.i, 4294967295
  %bz.i251.i = icmp eq i64 %blen.i250.i, 0
  br i1 %bz.i251.i, label %archx_str_concat.exit294.thread.i, label %calc_tot.i252.i

archx_str_concat.exit294.thread.i:                ; preds = %archx_str_from_float.exit650.i
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i246.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

calc_tot.i252.i:                                  ; preds = %archx_str_from_float.exit650.i
  %tot.i253.i = add nuw nsw i64 %blen.i250.i, 5
  %too_big.i254.i = icmp ugt i64 %blen.i250.i, 2147483642
  br i1 %too_big.i254.i, label %oom.i278.i, label %mat_a.i255.i

oom.i278.i:                                       ; preds = %alloc_heap.i264.i, %calc_tot.i252.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i255.i:                                     ; preds = %calc_tot.i252.i
  %bshort.i257.i = icmp ult i64 %blen.i250.i, 13
  br i1 %bshort.i257.i, label %build.i261.i, label %build.i261.thread.i

build.i261.thread.i:                              ; preds = %mat_a.i255.i
  %braw.i259.i = and i64 %bw1.i249.i, -4
  %blptr.i260.i = inttoptr i64 %braw.i259.i to ptr
  br label %alloc_heap.i264.i

build.i261.i:                                     ; preds = %mat_a.i255.i
  %bp4.i289.i = lshr i64 %bw0.i248.i, 32
  %bp4_32.i290.i = trunc i64 %bp4.i289.i to i32
  store i32 %bp4_32.i290.i, ptr %btmp.i246.i, align 4
  store i64 %bw1.i249.i, ptr %btmp4.i291.i, align 4
  %fits_sso.i263.i = icmp ult i64 %blen.i250.i, 8
  br i1 %fits_sso.i263.i, label %archx_str_concat.exit294.thread917.i, label %alloc_heap.i264.i

archx_str_concat.exit294.thread917.i:             ; preds = %build.i261.i
  store i56 0, ptr %out_sso.i247.sroa.6.sroa.5.sroa.0.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i247.sroa.6.sroa.5.sroa.0.i, ptr nonnull align 4 %btmp.i246.i, i64 %blen.i250.i, i1 false)
  %out_sso.i247.sroa.6.sroa.5.sroa.0.i.0.out_sso.i247.sroa.6.sroa.5.sroa.0.i.0.out_sso.i247.sroa.6.sroa.5.sroa.0.i.0.out_sso.i247.sroa.6.sroa.5.sroa.0.0.out_sso.i247.sroa.6.sroa.5.sroa.0.0.out_sso.i247.sroa.6.sroa.5.sroa.0.0.out_sso.i247.sroa.6.sroa.5.0.out_sso.i247.sroa.6.8.rw1.i285.i = load i56, ptr %out_sso.i247.sroa.6.sroa.5.sroa.0.i, align 8
  %out_sso.i247.sroa.6.sroa.5.0.insert.ext.i = zext i56 %out_sso.i247.sroa.6.sroa.5.sroa.0.i.0.out_sso.i247.sroa.6.sroa.5.sroa.0.i.0.out_sso.i247.sroa.6.sroa.5.sroa.0.i.0.out_sso.i247.sroa.6.sroa.5.sroa.0.0.out_sso.i247.sroa.6.sroa.5.sroa.0.0.out_sso.i247.sroa.6.sroa.5.sroa.0.0.out_sso.i247.sroa.6.sroa.5.0.out_sso.i247.sroa.6.8.rw1.i285.i to i64
  %out_sso.i247.sroa.6.sroa.5.0.insert.shift.i = shl nuw i64 %out_sso.i247.sroa.6.sroa.5.0.insert.ext.i, 8
  %out_sso.i247.sroa.6.sroa.0.0.insert.insert.i = or disjoint i64 %out_sso.i247.sroa.6.sroa.5.0.insert.shift.i, 58
  %out_sso.i247.sroa.0.sroa.0.0.insert.insert.pn919.i = or disjoint i64 %tot.i253.i, 8386658471394672640
  %rs0.i286.pn920.i = insertvalue %ArchxStr undef, i64 %out_sso.i247.sroa.0.sroa.0.0.insert.insert.pn919.i, 0
  %common.ret.op.i277921.i = insertvalue %ArchxStr %rs0.i286.pn920.i, i64 %out_sso.i247.sroa.6.sroa.0.0.insert.insert.i, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i246.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

alloc_heap.i264.i:                                ; preds = %build.i261.i, %build.i261.thread.i
  %bptr.i262916.i = phi ptr [ %blptr.i260.i, %build.i261.thread.i ], [ %btmp.i246.i, %build.i261.i ]
  %hp.i265.i = call noalias align 16 ptr @malloc(i64 %tot.i253.i)
  %hnull.i266.i = icmp eq ptr %hp.i265.i, null
  br i1 %hnull.i266.i, label %oom.i278.i, label %archx_str_concat.exit294.i

archx_str_concat.exit294.i:                       ; preds = %alloc_heap.i264.i
  %hp_i.i268.i = ptrtoint ptr %hp.i265.i to i64
  %htagged.i269.i = or disjoint i64 %hp_i.i268.i, 1
  store i32 1952671090, ptr %hp.i265.i, align 16
  %atmp.i245.sroa.5.0.hp.i265.sroa_idx.i = getelementptr inbounds i8, ptr %hp.i265.i, i64 4
  store i8 58, ptr %atmp.i245.sroa.5.0.hp.i265.sroa_idx.i, align 4
  %dst_b.i270.i = getelementptr inbounds i8, ptr %hp.i265.i, i64 5
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i270.i, ptr nonnull align 1 %bptr.i262916.i, i64 %blen.i250.i, i1 false)
  %out_sso.i247.sroa.0.sroa.0.0.insert.insert.pn.i = or disjoint i64 %tot.i253.i, 8386658471394672640
  %rs0.i286.pn.i = insertvalue %ArchxStr undef, i64 %out_sso.i247.sroa.0.sroa.0.0.insert.insert.pn.i, 0
  %common.ret.op.i277.i = insertvalue %ArchxStr %rs0.i286.pn.i, i64 %htagged.i269.i, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i246.i)
  %tag.i87.i = and i64 %bw1.i249.i, 1
  %owned.not.i88.i = icmp eq i64 %tag.i87.i, 0
  %or.cond862.i = select i1 %bshort.i257.i, i1 true, i1 %owned.not.i88.i
  br i1 %or.cond862.i, label %archx_fn_14_enums_matching_14_describe_shape.exit, label %do_free.i89.i

do_free.i89.i:                                    ; preds = %archx_str_concat.exit294.i
  %raw.i90.i = and i64 %bw1.i249.i, -2
  %ptr.i91.i = inttoptr i64 %raw.i90.i to ptr
  call void @free(ptr %ptr.i91.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

dup_heap.i.i1898:                                 ; preds = %archx_enum_clone_Shape.exit.thread.i
  %dst.i.i1899 = call noalias align 16 ptr @malloc(i64 %len.i664.i.pre-phi)
  %isnull.i.i1900 = icmp eq ptr %dst.i.i1899, null
  br i1 %isnull.i.i1900, label %oom.i670.i, label %copy.i.i1901

oom.i670.i:                                       ; preds = %dup_heap.i.i1898
  call fastcc void @archx_oom_fail()
  unreachable

copy.i.i1901:                                     ; preds = %dup_heap.i.i1898
  %src_i.i.i1902 = and i64 %t3.fca.1.extract.i.i.pre-phi, -4
  %src.i.i1903 = inttoptr i64 %src_i.i.i1902 to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i.i1899, ptr nonnull align 4 %src.i.i1903, i64 %len.i664.i.pre-phi, i1 false)
  %dst_i.i.i1904 = ptrtoint ptr %dst.i.i1899 to i64
  %tagged.i.i1905 = or disjoint i64 %dst_i.i.i1904, 1
  %.pre2217 = extractvalue %ArchxStr %common.ret.op.i.i.i, 0
  %.pre2219 = and i64 %.pre2217, 4294967295
  br label %archx_str_clone.exit.i1907

archx_str_clone.exit.i1907:                       ; preds = %copy.i.i1901, %archx_enum_clone_Shape.exit.thread.i
  %alen.i.i.pre-phi = phi i64 [ %.pre2219, %copy.i.i1901 ], [ %len.i664.i.pre-phi, %archx_enum_clone_Shape.exit.thread.i ]
  %aw1.i.i.pre-phi = phi i64 [ %tagged.i.i1905, %copy.i.i1901 ], [ %t3.fca.1.extract.i.i.pre-phi, %archx_enum_clone_Shape.exit.thread.i ]
  %aw0.i.i.pre-phi = phi i64 [ %.pre2217, %copy.i.i1901 ], [ %t3.fca.0.extract.i.i.pre-phi, %archx_enum_clone_Shape.exit.thread.i ]
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i295.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i297.i)
  %az.i.i = icmp eq i64 %alen.i.i.pre-phi, 0
  br i1 %az.i.i, label %archx_str_concat.exit332.i, label %chk_bz.i.i

chk_bz.i.i:                                       ; preds = %archx_str_clone.exit.i1907
  %tot.i299.i = add nuw nsw i64 %alen.i.i.pre-phi, 1
  %too_big.i300.i = icmp ugt i64 %alen.i.i.pre-phi, 2147483646
  br i1 %too_big.i300.i, label %oom.i321.i, label %mat_a.i301.i

oom.i321.i:                                       ; preds = %alloc_heap.i307.i, %chk_bz.i.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i301.i:                                     ; preds = %chk_bz.i.i
  %ashort.i.i = icmp ult i64 %alen.i.i.pre-phi, 13
  br i1 %ashort.i.i, label %mat_b.i.i, label %mat_b.i.thread.i

mat_b.i.thread.i:                                 ; preds = %mat_a.i301.i
  %araw.i.i = and i64 %aw1.i.i.pre-phi, -4
  %alptr.i.i = inttoptr i64 %araw.i.i to ptr
  br label %alloc_heap.i307.i

mat_b.i.i:                                        ; preds = %mat_a.i301.i
  %ap4.i.i = lshr i64 %aw0.i.i.pre-phi, 32
  %ap4_32.i.i = trunc i64 %ap4.i.i to i32
  store i32 %ap4_32.i.i, ptr %atmp.i295.i, align 4
  store i64 %aw1.i.i.pre-phi, ptr %atmp4.i331.i, align 4
  %fits_sso.i306.not.i = icmp eq i64 %alen.i.i.pre-phi, 12
  br i1 %fits_sso.i306.not.i, label %alloc_heap.i307.i, label %build_sso.i322.i

build_sso.i322.i:                                 ; preds = %mat_b.i.i
  %tot32.i324.i = trunc i64 %tot.i299.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i297.i, i8 0, i64 16, i1 false)
  store i32 %tot32.i324.i, ptr %out_sso.i297.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i325.i, ptr nonnull align 4 %atmp.i295.i, i64 %alen.i.i.pre-phi, i1 false)
  %sso_dst_b.i326.i = getelementptr inbounds i8, ptr %sso_dst_a.i325.i, i64 %alen.i.i.pre-phi
  store i8 64, ptr %sso_dst_b.i326.i, align 1
  %rw0.i327.i = load i64, ptr %out_sso.i297.i, align 8
  %rw1.i328.i = load i64, ptr %out_sso8.i323.i, align 8
  %rs0.i329.i = insertvalue %ArchxStr poison, i64 %rw0.i327.i, 0
  %rs1.i330.i = insertvalue %ArchxStr %rs0.i329.i, i64 %rw1.i328.i, 1
  br label %archx_str_concat.exit332.i

alloc_heap.i307.i:                                ; preds = %mat_b.i.i, %mat_b.i.thread.i
  %aptr.i847.i = phi ptr [ %alptr.i.i, %mat_b.i.thread.i ], [ %atmp.i295.i, %mat_b.i.i ]
  %hp.i308.i = call noalias align 16 ptr @malloc(i64 %tot.i299.i)
  %hnull.i309.i = icmp eq ptr %hp.i308.i, null
  br i1 %hnull.i309.i, label %oom.i321.i, label %copy_long.i310.i

copy_long.i310.i:                                 ; preds = %alloc_heap.i307.i
  %hp_i.i311.i = ptrtoint ptr %hp.i308.i to i64
  %htagged.i312.i = or disjoint i64 %hp_i.i311.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i308.i, ptr nonnull align 1 %aptr.i847.i, i64 %alen.i.i.pre-phi, i1 false)
  %dst_b.i313.i = getelementptr inbounds i8, ptr %hp.i308.i, i64 %alen.i.i.pre-phi
  store i8 64, ptr %dst_b.i313.i, align 1
  %pref32.i314.i = load i32, ptr %hp.i308.i, align 16
  %pref64.i315.i = zext i32 %pref32.i314.i to i64
  %pref_sh.i316.i = shl nuw i64 %pref64.i315.i, 32
  %w0_out.i317.i = or disjoint i64 %pref_sh.i316.i, %tot.i299.i
  %ls0.i318.i = insertvalue %ArchxStr poison, i64 %w0_out.i317.i, 0
  %ls1.i319.i = insertvalue %ArchxStr %ls0.i318.i, i64 %htagged.i312.i, 1
  br label %archx_str_concat.exit332.i

archx_str_concat.exit332.i:                       ; preds = %copy_long.i310.i, %build_sso.i322.i, %archx_str_clone.exit.i1907
  %common.ret.op.i320.i = phi %ArchxStr [ %rs1.i330.i, %build_sso.i322.i ], [ %ls1.i319.i, %copy_long.i310.i ], [ { i64 274877906945, i64 0 }, %archx_str_clone.exit.i1907 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i295.i)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i297.i)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i673.i)
  %n32.i.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i673.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t132.unpack58.unpack63)
  %len.i674.i = sext i32 %n32.i.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i672.i)
  %z.i.i675.i = icmp slt i32 %n32.i.i, 1
  br i1 %z.i.i675.i, label %archx_str_from_int.exit.i, label %chk_sso.i.i676.i

oom.i.i691.i:                                     ; preds = %alloc_heap.i.i678.i
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i676.i:                                 ; preds = %archx_str_concat.exit332.i
  %short.i.i677.i = icmp ult i32 %n32.i.i, 13
  br i1 %short.i.i677.i, label %pack_sso.i.i692.i, label %alloc_heap.i.i678.i

pack_sso.i.i692.i:                                ; preds = %chk_sso.i.i676.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i672.i, i8 0, i64 16, i1 false)
  store i32 %n32.i.i, ptr %sso.i.i672.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i672.i.4.sroa_idx, ptr nonnull align 8 %buf.i673.i, i64 %len.i674.i, i1 false)
  %sso.i.i672.i.0.sso.i.i672.i.0.sso.i.i672.i.0.sso.i.i672.0.sso.i.i672.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i694.i = load i64, ptr %sso.i.i672.i, align 8
  %sso.i.i672.i.8.sso.i.i672.i.8.sso.i.i672.i.8.sso.i.i672.8.sso.i.i672.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i696.i = load i64, ptr %sso.i.i672.i.8.sroa_idx, align 8
  %ss0.i.i697.i = insertvalue %ArchxStr poison, i64 %sso.i.i672.i.0.sso.i.i672.i.0.sso.i.i672.i.0.sso.i.i672.0.sso.i.i672.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i694.i, 0
  %ss1.i.i698.i = insertvalue %ArchxStr %ss0.i.i697.i, i64 %sso.i.i672.i.8.sso.i.i672.i.8.sso.i.i672.i.8.sso.i.i672.8.sso.i.i672.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i696.i, 1
  br label %archx_str_from_int.exit.i

alloc_heap.i.i678.i:                              ; preds = %chk_sso.i.i676.i
  %hp.i.i679.i = call noalias align 16 ptr @malloc(i64 %len.i674.i)
  %hnull.i.i680.i = icmp eq ptr %hp.i.i679.i, null
  br i1 %hnull.i.i680.i, label %oom.i.i691.i, label %copy_long.i.i681.i

copy_long.i.i681.i:                               ; preds = %alloc_heap.i.i678.i
  %hp_i.i.i682.i = ptrtoint ptr %hp.i.i679.i to i64
  %htagged.i.i683.i = or disjoint i64 %hp_i.i.i682.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i679.i, ptr nonnull align 8 %buf.i673.i, i64 %len.i674.i, i1 false)
  %pref32.i.i684.i = load i32, ptr %hp.i.i679.i, align 16
  %pref64.i.i685.i = zext i32 %pref32.i.i684.i to i64
  %pref_sh.i.i686.i = shl nuw i64 %pref64.i.i685.i, 32
  %w0_out.i.i687.i = or disjoint i64 %pref_sh.i.i686.i, %len.i674.i
  %ls0.i.i688.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i687.i, 0
  %ls1.i.i689.i = insertvalue %ArchxStr %ls0.i.i688.i, i64 %htagged.i.i683.i, 1
  br label %archx_str_from_int.exit.i

archx_str_from_int.exit.i:                        ; preds = %copy_long.i.i681.i, %pack_sso.i.i692.i, %archx_str_concat.exit332.i
  %common.ret.op.i.i690.i = phi %ArchxStr [ %ss1.i.i698.i, %pack_sso.i.i692.i ], [ %ls1.i.i689.i, %copy_long.i.i681.i ], [ zeroinitializer, %archx_str_concat.exit332.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i672.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i673.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i333.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i334.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i335.i)
  %aw0.i336.i = extractvalue %ArchxStr %common.ret.op.i320.i, 0
  %aw1.i337.i = extractvalue %ArchxStr %common.ret.op.i320.i, 1
  %bw0.i338.i = extractvalue %ArchxStr %common.ret.op.i.i690.i, 0
  %bw1.i339.i = extractvalue %ArchxStr %common.ret.op.i.i690.i, 1
  %alen.i340.i = and i64 %aw0.i336.i, 4294967295
  %blen.i341.i = and i64 %bw0.i338.i, 4294967295
  %az.i342.i = icmp eq i64 %alen.i340.i, 0
  br i1 %az.i342.i, label %ret_b_clone.i396.i, label %chk_bz.i343.i

ret_b_clone.i396.i:                               ; preds = %archx_str_from_int.exit.i
  %long.i701.i = icmp ult i64 %blen.i341.i, 13
  %tag.i705.i = and i64 %bw1.i339.i, 3
  %owned.not.i706.i = icmp eq i64 %tag.i705.i, 0
  %or.cond864.i = select i1 %long.i701.i, i1 true, i1 %owned.not.i706.i
  br i1 %or.cond864.i, label %archx_str_concat.exit398.i, label %dup_heap.i707.i

dup_heap.i707.i:                                  ; preds = %ret_b_clone.i396.i
  %dst.i708.i = call noalias align 16 ptr @malloc(i64 %blen.i341.i)
  %isnull.i709.i = icmp eq ptr %dst.i708.i, null
  br i1 %isnull.i709.i, label %oom.i716.i, label %copy.i710.i

oom.i716.i:                                       ; preds = %dup_heap.i707.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i710.i:                                      ; preds = %dup_heap.i707.i
  %src_i.i711.i = and i64 %bw1.i339.i, -4
  %src.i712.i = inttoptr i64 %src_i.i711.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i708.i, ptr nonnull align 4 %src.i712.i, i64 %blen.i341.i, i1 false)
  %dst_i.i713.i = ptrtoint ptr %dst.i708.i to i64
  %tagged.i714.i = or disjoint i64 %dst_i.i713.i, 1
  %out.i715.i = insertvalue %ArchxStr %common.ret.op.i.i690.i, i64 %tagged.i714.i, 1
  br label %archx_str_concat.exit398.i

chk_bz.i343.i:                                    ; preds = %archx_str_from_int.exit.i
  %bz.i344.i = icmp eq i64 %blen.i341.i, 0
  br i1 %bz.i344.i, label %ret_a_clone.i394.i, label %calc_tot.i345.i

ret_a_clone.i394.i:                               ; preds = %chk_bz.i343.i
  %long.i720.i = icmp ult i64 %alen.i340.i, 13
  %tag.i724.i = and i64 %aw1.i337.i, 3
  %owned.not.i725.i = icmp eq i64 %tag.i724.i, 0
  %or.cond865.i = select i1 %long.i720.i, i1 true, i1 %owned.not.i725.i
  br i1 %or.cond865.i, label %archx_str_concat.exit398.i, label %dup_heap.i726.i

dup_heap.i726.i:                                  ; preds = %ret_a_clone.i394.i
  %dst.i727.i = call noalias align 16 ptr @malloc(i64 %alen.i340.i)
  %isnull.i728.i = icmp eq ptr %dst.i727.i, null
  br i1 %isnull.i728.i, label %oom.i735.i, label %copy.i729.i

oom.i735.i:                                       ; preds = %dup_heap.i726.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i729.i:                                      ; preds = %dup_heap.i726.i
  %src_i.i730.i = and i64 %aw1.i337.i, -4
  %src.i731.i = inttoptr i64 %src_i.i730.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i727.i, ptr nonnull align 4 %src.i731.i, i64 %alen.i340.i, i1 false)
  %dst_i.i732.i = ptrtoint ptr %dst.i727.i to i64
  %tagged.i733.i = or disjoint i64 %dst_i.i732.i, 1
  %out.i734.i = insertvalue %ArchxStr %common.ret.op.i320.i, i64 %tagged.i733.i, 1
  br label %archx_str_concat.exit398.i

calc_tot.i345.i:                                  ; preds = %chk_bz.i343.i
  %tot.i346.i = add nuw nsw i64 %blen.i341.i, %alen.i340.i
  %too_big.i347.i = icmp ugt i64 %tot.i346.i, 2147483647
  br i1 %too_big.i347.i, label %oom.i376.i, label %mat_a.i348.i

oom.i376.i:                                       ; preds = %alloc_heap.i362.i, %calc_tot.i345.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i348.i:                                     ; preds = %calc_tot.i345.i
  %ashort.i349.i = icmp ult i64 %alen.i340.i, 13
  br i1 %ashort.i349.i, label %mat_a_short.i390.i, label %mat_a_long.i350.i

mat_a_short.i390.i:                               ; preds = %mat_a.i348.i
  %ap4.i391.i = lshr i64 %aw0.i336.i, 32
  %ap4_32.i392.i = trunc i64 %ap4.i391.i to i32
  store i32 %ap4_32.i392.i, ptr %atmp.i333.i, align 4
  store i64 %aw1.i337.i, ptr %atmp4.i393.i, align 4
  br label %mat_b.i353.i

mat_a_long.i350.i:                                ; preds = %mat_a.i348.i
  %araw.i351.i = and i64 %aw1.i337.i, -4
  %alptr.i352.i = inttoptr i64 %araw.i351.i to ptr
  br label %mat_b.i353.i

mat_b.i353.i:                                     ; preds = %mat_a_long.i350.i, %mat_a_short.i390.i
  %aptr.i354.i = phi ptr [ %atmp.i333.i, %mat_a_short.i390.i ], [ %alptr.i352.i, %mat_a_long.i350.i ]
  %bshort.i355.i = icmp ult i64 %blen.i341.i, 13
  br i1 %bshort.i355.i, label %mat_b_short.i386.i, label %mat_b_long.i356.i

mat_b_short.i386.i:                               ; preds = %mat_b.i353.i
  %bp4.i387.i = lshr i64 %bw0.i338.i, 32
  %bp4_32.i388.i = trunc i64 %bp4.i387.i to i32
  store i32 %bp4_32.i388.i, ptr %btmp.i334.i, align 4
  store i64 %bw1.i339.i, ptr %btmp4.i389.i, align 4
  br label %build.i359.i

mat_b_long.i356.i:                                ; preds = %mat_b.i353.i
  %braw.i357.i = and i64 %bw1.i339.i, -4
  %blptr.i358.i = inttoptr i64 %braw.i357.i to ptr
  br label %build.i359.i

build.i359.i:                                     ; preds = %mat_b_long.i356.i, %mat_b_short.i386.i
  %bptr.i360.i = phi ptr [ %btmp.i334.i, %mat_b_short.i386.i ], [ %blptr.i358.i, %mat_b_long.i356.i ]
  %fits_sso.i361.i = icmp ult i64 %tot.i346.i, 13
  br i1 %fits_sso.i361.i, label %build_sso.i377.i, label %alloc_heap.i362.i

build_sso.i377.i:                                 ; preds = %build.i359.i
  %tot32.i379.i = trunc i64 %tot.i346.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i335.i, i8 0, i64 16, i1 false)
  store i32 %tot32.i379.i, ptr %out_sso.i335.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i380.i, ptr nonnull align 1 %aptr.i354.i, i64 %alen.i340.i, i1 false)
  %sso_dst_b.i381.i = getelementptr inbounds i8, ptr %sso_dst_a.i380.i, i64 %alen.i340.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i381.i, ptr nonnull align 1 %bptr.i360.i, i64 %blen.i341.i, i1 false)
  %rw0.i382.i = load i64, ptr %out_sso.i335.i, align 8
  %rw1.i383.i = load i64, ptr %out_sso8.i378.i, align 8
  %rs0.i384.i = insertvalue %ArchxStr poison, i64 %rw0.i382.i, 0
  %rs1.i385.i = insertvalue %ArchxStr %rs0.i384.i, i64 %rw1.i383.i, 1
  br label %archx_str_concat.exit398.i

alloc_heap.i362.i:                                ; preds = %build.i359.i
  %hp.i363.i = call noalias align 16 ptr @malloc(i64 %tot.i346.i)
  %hnull.i364.i = icmp eq ptr %hp.i363.i, null
  br i1 %hnull.i364.i, label %oom.i376.i, label %copy_long.i365.i

copy_long.i365.i:                                 ; preds = %alloc_heap.i362.i
  %hp_i.i366.i = ptrtoint ptr %hp.i363.i to i64
  %htagged.i367.i = or disjoint i64 %hp_i.i366.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i363.i, ptr nonnull align 1 %aptr.i354.i, i64 %alen.i340.i, i1 false)
  %dst_b.i368.i = getelementptr inbounds i8, ptr %hp.i363.i, i64 %alen.i340.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i368.i, ptr nonnull align 1 %bptr.i360.i, i64 %blen.i341.i, i1 false)
  %pref32.i369.i = load i32, ptr %hp.i363.i, align 16
  %pref64.i370.i = zext i32 %pref32.i369.i to i64
  %pref_sh.i371.i = shl nuw i64 %pref64.i370.i, 32
  %w0_out.i372.i = or disjoint i64 %pref_sh.i371.i, %tot.i346.i
  %ls0.i373.i = insertvalue %ArchxStr poison, i64 %w0_out.i372.i, 0
  %ls1.i374.i = insertvalue %ArchxStr %ls0.i373.i, i64 %htagged.i367.i, 1
  br label %archx_str_concat.exit398.i

archx_str_concat.exit398.i:                       ; preds = %copy_long.i365.i, %build_sso.i377.i, %copy.i729.i, %ret_a_clone.i394.i, %copy.i710.i, %ret_b_clone.i396.i
  %common.ret.op.i375.i = phi %ArchxStr [ %rs1.i385.i, %build_sso.i377.i ], [ %ls1.i374.i, %copy_long.i365.i ], [ %out.i715.i, %copy.i710.i ], [ %common.ret.op.i.i690.i, %ret_b_clone.i396.i ], [ %out.i734.i, %copy.i729.i ], [ %common.ret.op.i320.i, %ret_a_clone.i394.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i333.i)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i334.i)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i335.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i399.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i401.i)
  %aw0.i402.i = extractvalue %ArchxStr %common.ret.op.i375.i, 0
  %aw1.i403.i = extractvalue %ArchxStr %common.ret.op.i375.i, 1
  %alen.i404.i = and i64 %aw0.i402.i, 4294967295
  %az.i405.i = icmp eq i64 %alen.i404.i, 0
  br i1 %az.i405.i, label %archx_str_concat.exit452.i, label %chk_bz.i406.i

chk_bz.i406.i:                                    ; preds = %archx_str_concat.exit398.i
  %tot.i408.i = add nuw nsw i64 %alen.i404.i, 1
  %too_big.i409.i = icmp ugt i64 %alen.i404.i, 2147483646
  br i1 %too_big.i409.i, label %oom.i436.i, label %mat_a.i410.i

oom.i436.i:                                       ; preds = %alloc_heap.i422.i, %chk_bz.i406.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i410.i:                                     ; preds = %chk_bz.i406.i
  %ashort.i411.i = icmp ult i64 %alen.i404.i, 13
  br i1 %ashort.i411.i, label %mat_b.i415.i, label %mat_b.i415.thread.i

mat_b.i415.thread.i:                              ; preds = %mat_a.i410.i
  %araw.i413.i = and i64 %aw1.i403.i, -4
  %alptr.i414.i = inttoptr i64 %araw.i413.i to ptr
  br label %alloc_heap.i422.i

mat_b.i415.i:                                     ; preds = %mat_a.i410.i
  %ap4.i447.i = lshr i64 %aw0.i402.i, 32
  %ap4_32.i448.i = trunc i64 %ap4.i447.i to i32
  store i32 %ap4_32.i448.i, ptr %atmp.i399.i, align 4
  store i64 %aw1.i403.i, ptr %atmp4.i449.i, align 4
  %fits_sso.i421.not.i = icmp eq i64 %alen.i404.i, 12
  br i1 %fits_sso.i421.not.i, label %alloc_heap.i422.i, label %build_sso.i437.i

build_sso.i437.i:                                 ; preds = %mat_b.i415.i
  %tot32.i439.i = trunc i64 %tot.i408.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i401.i, i8 0, i64 16, i1 false)
  store i32 %tot32.i439.i, ptr %out_sso.i401.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i440.i, ptr nonnull align 4 %atmp.i399.i, i64 %alen.i404.i, i1 false)
  %sso_dst_b.i441.i = getelementptr inbounds i8, ptr %sso_dst_a.i440.i, i64 %alen.i404.i
  store i8 44, ptr %sso_dst_b.i441.i, align 1
  %rw0.i442.i = load i64, ptr %out_sso.i401.i, align 8
  %rw1.i443.i = load i64, ptr %out_sso8.i438.i, align 8
  %rs0.i444.i = insertvalue %ArchxStr poison, i64 %rw0.i442.i, 0
  %rs1.i445.i = insertvalue %ArchxStr %rs0.i444.i, i64 %rw1.i443.i, 1
  br label %archx_str_concat.exit452.i

alloc_heap.i422.i:                                ; preds = %mat_b.i415.i, %mat_b.i415.thread.i
  %aptr.i416850.i = phi ptr [ %alptr.i414.i, %mat_b.i415.thread.i ], [ %atmp.i399.i, %mat_b.i415.i ]
  %hp.i423.i = call noalias align 16 ptr @malloc(i64 %tot.i408.i)
  %hnull.i424.i = icmp eq ptr %hp.i423.i, null
  br i1 %hnull.i424.i, label %oom.i436.i, label %copy_long.i425.i

copy_long.i425.i:                                 ; preds = %alloc_heap.i422.i
  %hp_i.i426.i = ptrtoint ptr %hp.i423.i to i64
  %htagged.i427.i = or disjoint i64 %hp_i.i426.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i423.i, ptr nonnull align 1 %aptr.i416850.i, i64 %alen.i404.i, i1 false)
  %dst_b.i428.i = getelementptr inbounds i8, ptr %hp.i423.i, i64 %alen.i404.i
  store i8 44, ptr %dst_b.i428.i, align 1
  %pref32.i429.i = load i32, ptr %hp.i423.i, align 16
  %pref64.i430.i = zext i32 %pref32.i429.i to i64
  %pref_sh.i431.i = shl nuw i64 %pref64.i430.i, 32
  %w0_out.i432.i = or disjoint i64 %pref_sh.i431.i, %tot.i408.i
  %ls0.i433.i = insertvalue %ArchxStr poison, i64 %w0_out.i432.i, 0
  %ls1.i434.i = insertvalue %ArchxStr %ls0.i433.i, i64 %htagged.i427.i, 1
  br label %archx_str_concat.exit452.i

archx_str_concat.exit452.i:                       ; preds = %copy_long.i425.i, %build_sso.i437.i, %archx_str_concat.exit398.i
  %common.ret.op.i435.i = phi %ArchxStr [ %rs1.i445.i, %build_sso.i437.i ], [ %ls1.i434.i, %copy_long.i425.i ], [ { i64 188978561025, i64 0 }, %archx_str_concat.exit398.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i399.i)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i401.i)
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i739.i)
  %n32.i740.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i739.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %t132.unpack58.unpack65)
  %len.i741.i = sext i32 %n32.i740.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i738.i)
  %z.i.i742.i = icmp slt i32 %n32.i740.i, 1
  br i1 %z.i.i742.i, label %archx_str_from_int.exit766.i, label %chk_sso.i.i743.i

oom.i.i758.i:                                     ; preds = %alloc_heap.i.i745.i
  call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i743.i:                                 ; preds = %archx_str_concat.exit452.i
  %short.i.i744.i = icmp ult i32 %n32.i740.i, 13
  br i1 %short.i.i744.i, label %pack_sso.i.i759.i, label %alloc_heap.i.i745.i

pack_sso.i.i759.i:                                ; preds = %chk_sso.i.i743.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i738.i, i8 0, i64 16, i1 false)
  store i32 %n32.i740.i, ptr %sso.i.i738.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i738.i.4.sroa_idx, ptr nonnull align 8 %buf.i739.i, i64 %len.i741.i, i1 false)
  %sso.i.i738.i.0.sso.i.i738.i.0.sso.i.i738.i.0.sso.i.i738.0.sso.i.i738.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i761.i = load i64, ptr %sso.i.i738.i, align 8
  %sso.i.i738.i.8.sso.i.i738.i.8.sso.i.i738.i.8.sso.i.i738.8.sso.i.i738.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i763.i = load i64, ptr %sso.i.i738.i.8.sroa_idx, align 8
  %ss0.i.i764.i = insertvalue %ArchxStr poison, i64 %sso.i.i738.i.0.sso.i.i738.i.0.sso.i.i738.i.0.sso.i.i738.0.sso.i.i738.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i761.i, 0
  %ss1.i.i765.i = insertvalue %ArchxStr %ss0.i.i764.i, i64 %sso.i.i738.i.8.sso.i.i738.i.8.sso.i.i738.i.8.sso.i.i738.8.sso.i.i738.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i763.i, 1
  br label %archx_str_from_int.exit766.i

alloc_heap.i.i745.i:                              ; preds = %chk_sso.i.i743.i
  %hp.i.i746.i = call noalias align 16 ptr @malloc(i64 %len.i741.i)
  %hnull.i.i747.i = icmp eq ptr %hp.i.i746.i, null
  br i1 %hnull.i.i747.i, label %oom.i.i758.i, label %copy_long.i.i748.i

copy_long.i.i748.i:                               ; preds = %alloc_heap.i.i745.i
  %hp_i.i.i749.i = ptrtoint ptr %hp.i.i746.i to i64
  %htagged.i.i750.i = or disjoint i64 %hp_i.i.i749.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i746.i, ptr nonnull align 8 %buf.i739.i, i64 %len.i741.i, i1 false)
  %pref32.i.i751.i = load i32, ptr %hp.i.i746.i, align 16
  %pref64.i.i752.i = zext i32 %pref32.i.i751.i to i64
  %pref_sh.i.i753.i = shl nuw i64 %pref64.i.i752.i, 32
  %w0_out.i.i754.i = or disjoint i64 %pref_sh.i.i753.i, %len.i741.i
  %ls0.i.i755.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i754.i, 0
  %ls1.i.i756.i = insertvalue %ArchxStr %ls0.i.i755.i, i64 %htagged.i.i750.i, 1
  br label %archx_str_from_int.exit766.i

archx_str_from_int.exit766.i:                     ; preds = %copy_long.i.i748.i, %pack_sso.i.i759.i, %archx_str_concat.exit452.i
  %common.ret.op.i.i757.i = phi %ArchxStr [ %ss1.i.i765.i, %pack_sso.i.i759.i ], [ %ls1.i.i756.i, %copy_long.i.i748.i ], [ zeroinitializer, %archx_str_concat.exit452.i ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i738.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i739.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %atmp.i453.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i454.i)
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %out_sso.i455.i)
  %aw0.i456.i = extractvalue %ArchxStr %common.ret.op.i435.i, 0
  %aw1.i457.i = extractvalue %ArchxStr %common.ret.op.i435.i, 1
  %bw0.i458.i = extractvalue %ArchxStr %common.ret.op.i.i757.i, 0
  %bw1.i459.i = extractvalue %ArchxStr %common.ret.op.i.i757.i, 1
  %alen.i460.i = and i64 %aw0.i456.i, 4294967295
  %blen.i461.i = and i64 %bw0.i458.i, 4294967295
  %az.i462.i = icmp eq i64 %alen.i460.i, 0
  br i1 %az.i462.i, label %ret_b_clone.i516.i, label %chk_bz.i463.i

ret_b_clone.i516.i:                               ; preds = %archx_str_from_int.exit766.i
  %long.i769.i = icmp ugt i64 %blen.i461.i, 12
  br i1 %long.i769.i, label %chk_tag.i771.i, label %archx_str_concat.exit518.thread.i

chk_tag.i771.i:                                   ; preds = %ret_b_clone.i516.i
  %tag.i773.i = and i64 %bw1.i459.i, 3
  %owned.not.i774.i = icmp eq i64 %tag.i773.i, 0
  br i1 %owned.not.i774.i, label %archx_str_concat.exit518.thread856.i, label %dup_heap.i775.i

dup_heap.i775.i:                                  ; preds = %chk_tag.i771.i
  %dst.i776.i = call noalias align 16 ptr @malloc(i64 %blen.i461.i)
  %isnull.i777.i = icmp eq ptr %dst.i776.i, null
  br i1 %isnull.i777.i, label %oom.i784.i, label %copy.i778.i

oom.i784.i:                                       ; preds = %dup_heap.i775.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i778.i:                                      ; preds = %dup_heap.i775.i
  %src_i.i779.i = and i64 %bw1.i459.i, -4
  %src.i780.i = inttoptr i64 %src_i.i779.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i776.i, ptr nonnull align 4 %src.i780.i, i64 %blen.i461.i, i1 false)
  %dst_i.i781.i = ptrtoint ptr %dst.i776.i to i64
  %tagged.i782.i = or disjoint i64 %dst_i.i781.i, 1
  %out.i783.i = insertvalue %ArchxStr %common.ret.op.i.i757.i, i64 %tagged.i782.i, 1
  br label %archx_str_concat.exit518.thread856.i

chk_bz.i463.i:                                    ; preds = %archx_str_from_int.exit766.i
  %bz.i464.i = icmp eq i64 %blen.i461.i, 0
  br i1 %bz.i464.i, label %ret_a_clone.i514.i, label %calc_tot.i465.i

ret_a_clone.i514.i:                               ; preds = %chk_bz.i463.i
  %long.i788.i = icmp ult i64 %alen.i460.i, 13
  %tag.i792.i = and i64 %aw1.i457.i, 3
  %owned.not.i793.i = icmp eq i64 %tag.i792.i, 0
  %or.cond866.i = select i1 %long.i788.i, i1 true, i1 %owned.not.i793.i
  br i1 %or.cond866.i, label %archx_str_concat.exit518.thread.i, label %dup_heap.i794.i

dup_heap.i794.i:                                  ; preds = %ret_a_clone.i514.i
  %dst.i795.i = call noalias align 16 ptr @malloc(i64 %alen.i460.i)
  %isnull.i796.i = icmp eq ptr %dst.i795.i, null
  br i1 %isnull.i796.i, label %oom.i803.i, label %copy.i797.i

oom.i803.i:                                       ; preds = %dup_heap.i794.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i797.i:                                      ; preds = %dup_heap.i794.i
  %src_i.i798.i = and i64 %aw1.i457.i, -4
  %src.i799.i = inttoptr i64 %src_i.i798.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i795.i, ptr nonnull align 4 %src.i799.i, i64 %alen.i460.i, i1 false)
  %dst_i.i800.i = ptrtoint ptr %dst.i795.i to i64
  %tagged.i801.i = or disjoint i64 %dst_i.i800.i, 1
  %out.i802.i = insertvalue %ArchxStr %common.ret.op.i435.i, i64 %tagged.i801.i, 1
  br label %archx_str_concat.exit518.thread.i

calc_tot.i465.i:                                  ; preds = %chk_bz.i463.i
  %tot.i466.i = add nuw nsw i64 %blen.i461.i, %alen.i460.i
  %too_big.i467.i = icmp ugt i64 %tot.i466.i, 2147483647
  br i1 %too_big.i467.i, label %oom.i496.i, label %mat_a.i468.i

oom.i496.i:                                       ; preds = %alloc_heap.i482.i, %calc_tot.i465.i
  call fastcc void @archx_oom_fail()
  unreachable

mat_a.i468.i:                                     ; preds = %calc_tot.i465.i
  %ashort.i469.i = icmp ult i64 %alen.i460.i, 13
  br i1 %ashort.i469.i, label %mat_a_short.i510.i, label %mat_a_long.i470.i

mat_a_short.i510.i:                               ; preds = %mat_a.i468.i
  %ap4.i511.i = lshr i64 %aw0.i456.i, 32
  %ap4_32.i512.i = trunc i64 %ap4.i511.i to i32
  store i32 %ap4_32.i512.i, ptr %atmp.i453.i, align 4
  store i64 %aw1.i457.i, ptr %atmp4.i513.i, align 4
  br label %mat_b.i473.i

mat_a_long.i470.i:                                ; preds = %mat_a.i468.i
  %araw.i471.i = and i64 %aw1.i457.i, -4
  %alptr.i472.i = inttoptr i64 %araw.i471.i to ptr
  br label %mat_b.i473.i

mat_b.i473.i:                                     ; preds = %mat_a_long.i470.i, %mat_a_short.i510.i
  %aptr.i474.i = phi ptr [ %atmp.i453.i, %mat_a_short.i510.i ], [ %alptr.i472.i, %mat_a_long.i470.i ]
  %bshort.i475.i = icmp ult i64 %blen.i461.i, 13
  br i1 %bshort.i475.i, label %mat_b_short.i506.i, label %mat_b_long.i476.i

mat_b_short.i506.i:                               ; preds = %mat_b.i473.i
  %bp4.i507.i = lshr i64 %bw0.i458.i, 32
  %bp4_32.i508.i = trunc i64 %bp4.i507.i to i32
  store i32 %bp4_32.i508.i, ptr %btmp.i454.i, align 4
  store i64 %bw1.i459.i, ptr %btmp4.i509.i, align 4
  br label %build.i479.i

mat_b_long.i476.i:                                ; preds = %mat_b.i473.i
  %braw.i477.i = and i64 %bw1.i459.i, -4
  %blptr.i478.i = inttoptr i64 %braw.i477.i to ptr
  br label %build.i479.i

build.i479.i:                                     ; preds = %mat_b_long.i476.i, %mat_b_short.i506.i
  %bptr.i480.i = phi ptr [ %btmp.i454.i, %mat_b_short.i506.i ], [ %blptr.i478.i, %mat_b_long.i476.i ]
  %fits_sso.i481.i = icmp ult i64 %tot.i466.i, 13
  br i1 %fits_sso.i481.i, label %build_sso.i497.i, label %alloc_heap.i482.i

build_sso.i497.i:                                 ; preds = %build.i479.i
  %tot32.i499.i = trunc i64 %tot.i466.i to i32
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %out_sso.i455.i, i8 0, i64 16, i1 false)
  store i32 %tot32.i499.i, ptr %out_sso.i455.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a.i500.i, ptr nonnull align 1 %aptr.i474.i, i64 %alen.i460.i, i1 false)
  %sso_dst_b.i501.i = getelementptr inbounds i8, ptr %sso_dst_a.i500.i, i64 %alen.i460.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b.i501.i, ptr nonnull align 1 %bptr.i480.i, i64 %blen.i461.i, i1 false)
  %rw0.i502.i = load i64, ptr %out_sso.i455.i, align 8
  %rw1.i503.i = load i64, ptr %out_sso8.i498.i, align 8
  br label %archx_str_concat.exit518.i

alloc_heap.i482.i:                                ; preds = %build.i479.i
  %hp.i483.i = call noalias align 16 ptr @malloc(i64 %tot.i466.i)
  %hnull.i484.i = icmp eq ptr %hp.i483.i, null
  br i1 %hnull.i484.i, label %oom.i496.i, label %copy_long.i485.i

copy_long.i485.i:                                 ; preds = %alloc_heap.i482.i
  %hp_i.i486.i = ptrtoint ptr %hp.i483.i to i64
  %htagged.i487.i = or disjoint i64 %hp_i.i486.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i483.i, ptr nonnull align 1 %aptr.i474.i, i64 %alen.i460.i, i1 false)
  %dst_b.i488.i = getelementptr inbounds i8, ptr %hp.i483.i, i64 %alen.i460.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i488.i, ptr nonnull align 1 %bptr.i480.i, i64 %blen.i461.i, i1 false)
  %pref32.i489.i = load i32, ptr %hp.i483.i, align 16
  %pref64.i490.i = zext i32 %pref32.i489.i to i64
  %pref_sh.i491.i = shl nuw i64 %pref64.i490.i, 32
  %w0_out.i492.i = or disjoint i64 %pref_sh.i491.i, %tot.i466.i
  br label %archx_str_concat.exit518.i

archx_str_concat.exit518.thread.i:                ; preds = %copy.i797.i, %ret_a_clone.i514.i, %ret_b_clone.i516.i
  %common.ret.op.i495.ph.i = phi %ArchxStr [ %common.ret.op.i435.i, %ret_a_clone.i514.i ], [ %out.i802.i, %copy.i797.i ], [ %common.ret.op.i.i757.i, %ret_b_clone.i516.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i453.i)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i454.i)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i455.i)
  br label %archx_str_drop.exit103.i

archx_str_concat.exit518.thread856.i:             ; preds = %copy.i778.i, %chk_tag.i771.i
  %common.ret.op.i495.ph855.i = phi %ArchxStr [ %common.ret.op.i.i757.i, %chk_tag.i771.i ], [ %out.i783.i, %copy.i778.i ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i453.i)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i454.i)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i455.i)
  br label %chk_tag.i96.i

archx_str_concat.exit518.i:                       ; preds = %copy_long.i485.i, %build_sso.i497.i
  %rw0.i502.pn.i = phi i64 [ %rw0.i502.i, %build_sso.i497.i ], [ %w0_out.i492.i, %copy_long.i485.i ]
  %rw1.i503.pn.i = phi i64 [ %rw1.i503.i, %build_sso.i497.i ], [ %htagged.i487.i, %copy_long.i485.i ]
  %rs0.i504.pn.i = insertvalue %ArchxStr undef, i64 %rw0.i502.pn.i, 0
  %common.ret.op.i495.i = insertvalue %ArchxStr %rs0.i504.pn.i, i64 %rw1.i503.pn.i, 1
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %atmp.i453.i)
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i454.i)
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %out_sso.i455.i)
  %long.i95.i = icmp ugt i64 %blen.i461.i, 12
  br i1 %long.i95.i, label %chk_tag.i96.i, label %archx_str_drop.exit103.i

chk_tag.i96.i:                                    ; preds = %archx_str_concat.exit518.i, %archx_str_concat.exit518.thread856.i
  %common.ret.op.i495859.i = phi %ArchxStr [ %common.ret.op.i495.ph855.i, %archx_str_concat.exit518.thread856.i ], [ %common.ret.op.i495.i, %archx_str_concat.exit518.i ]
  %tag.i98.i = and i64 %bw1.i459.i, 1
  %owned.not.i99.i = icmp eq i64 %tag.i98.i, 0
  br i1 %owned.not.i99.i, label %archx_str_drop.exit103.i, label %do_free.i100.i

do_free.i100.i:                                   ; preds = %chk_tag.i96.i
  %raw.i101.i = and i64 %bw1.i459.i, -2
  %ptr.i102.i = inttoptr i64 %raw.i101.i to ptr
  call void @free(ptr %ptr.i102.i)
  br label %archx_str_drop.exit103.i

archx_str_drop.exit103.i:                         ; preds = %do_free.i100.i, %chk_tag.i96.i, %archx_str_concat.exit518.i, %archx_str_concat.exit518.thread.i
  %common.ret.op.i495853.i = phi %ArchxStr [ %common.ret.op.i495.ph.i, %archx_str_concat.exit518.thread.i ], [ %common.ret.op.i495.i, %archx_str_concat.exit518.i ], [ %common.ret.op.i495859.i, %chk_tag.i96.i ], [ %common.ret.op.i495859.i, %do_free.i100.i ]
  %long.i106.i = icmp ult i64 %alen.i460.i, 13
  %tag.i109.i = and i64 %aw1.i457.i, 1
  %owned.not.i110.i = icmp eq i64 %tag.i109.i, 0
  %or.cond867.i = select i1 %long.i106.i, i1 true, i1 %owned.not.i110.i
  br i1 %or.cond867.i, label %archx_str_drop.exit114.i, label %do_free.i111.i

do_free.i111.i:                                   ; preds = %archx_str_drop.exit103.i
  %raw.i112.i = and i64 %aw1.i457.i, -2
  %ptr.i113.i = inttoptr i64 %raw.i112.i to ptr
  call void @free(ptr %ptr.i113.i)
  br label %archx_str_drop.exit114.i

archx_str_drop.exit114.i:                         ; preds = %do_free.i111.i, %archx_str_drop.exit103.i
  %long.i117.i = icmp ult i64 %alen.i404.i, 13
  %tag.i120.i = and i64 %aw1.i403.i, 1
  %owned.not.i121.i = icmp eq i64 %tag.i120.i, 0
  %or.cond868.i = select i1 %long.i117.i, i1 true, i1 %owned.not.i121.i
  br i1 %or.cond868.i, label %archx_str_drop.exit125.i, label %do_free.i122.i

do_free.i122.i:                                   ; preds = %archx_str_drop.exit114.i
  %raw.i123.i = and i64 %aw1.i403.i, -2
  %ptr.i124.i = inttoptr i64 %raw.i123.i to ptr
  call void @free(ptr %ptr.i124.i)
  br label %archx_str_drop.exit125.i

archx_str_drop.exit125.i:                         ; preds = %do_free.i122.i, %archx_str_drop.exit114.i
  %long.i128.i = icmp ult i64 %blen.i341.i, 13
  %tag.i131.i = and i64 %bw1.i339.i, 1
  %owned.not.i132.i = icmp eq i64 %tag.i131.i, 0
  %or.cond869.i = select i1 %long.i128.i, i1 true, i1 %owned.not.i132.i
  br i1 %or.cond869.i, label %archx_str_drop.exit136.i, label %do_free.i133.i

do_free.i133.i:                                   ; preds = %archx_str_drop.exit125.i
  %raw.i134.i = and i64 %bw1.i339.i, -2
  %ptr.i135.i = inttoptr i64 %raw.i134.i to ptr
  call void @free(ptr %ptr.i135.i)
  br label %archx_str_drop.exit136.i

archx_str_drop.exit136.i:                         ; preds = %do_free.i133.i, %archx_str_drop.exit125.i
  %long.i139.i = icmp ult i64 %alen.i340.i, 13
  %tag.i142.i = and i64 %aw1.i337.i, 1
  %owned.not.i143.i = icmp eq i64 %tag.i142.i, 0
  %or.cond870.i = select i1 %long.i139.i, i1 true, i1 %owned.not.i143.i
  br i1 %or.cond870.i, label %archx_str_drop.exit147.i, label %do_free.i144.i

do_free.i144.i:                                   ; preds = %archx_str_drop.exit136.i
  %raw.i145.i = and i64 %aw1.i337.i, -2
  %ptr.i146.i = inttoptr i64 %raw.i145.i to ptr
  call void @free(ptr %ptr.i146.i)
  br label %archx_str_drop.exit147.i

archx_str_drop.exit147.i:                         ; preds = %do_free.i144.i, %archx_str_drop.exit136.i
  %long.i150.i = icmp ult i64 %alen.i.i.pre-phi, 13
  %tag.i153.i = and i64 %aw1.i.i.pre-phi, 1
  %owned.not.i154.i = icmp eq i64 %tag.i153.i, 0
  %or.cond871.i = select i1 %long.i150.i, i1 true, i1 %owned.not.i154.i
  br i1 %or.cond871.i, label %v.2.i807.i, label %do_free.i155.i

do_free.i155.i:                                   ; preds = %archx_str_drop.exit147.i
  %raw.i156.i = and i64 %aw1.i.i.pre-phi, -2
  %ptr.i157.i = inttoptr i64 %raw.i156.i to ptr
  call void @free(ptr %ptr.i157.i)
  br label %v.2.i807.i

v.2.i807.i:                                       ; preds = %do_free.i155.i, %archx_str_drop.exit147.i
  %tag.i.i810.i = and i64 %t3.fca.1.extract.i.i.pre-phi, 1
  %owned.not.i.i811.i = icmp eq i64 %tag.i.i810.i, 0
  %or.cond.i812.i = select i1 %long.i665.i, i1 true, i1 %owned.not.i.i811.i
  br i1 %or.cond.i812.i, label %archx_fn_14_enums_matching_14_describe_shape.exit, label %do_free.i.i813.i

do_free.i.i813.i:                                 ; preds = %v.2.i807.i
  %raw.i.i814.i = and i64 %t3.fca.1.extract.i.i.pre-phi, -2
  %ptr.i.i815.i = inttoptr i64 %raw.i.i814.i to ptr
  call void @free(ptr %ptr.i.i815.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

archx_enum_drop_Shape.exit828.i:                  ; preds = %archx_enum_clone_Shape.exit
  %t90.i = icmp eq i64 %t132.unpack, 3
  call void @llvm.assume(i1 %t90.i)
  br label %archx_fn_14_enums_matching_14_describe_shape.exit

archx_fn_14_enums_matching_14_describe_shape.exit: ; preds = %archx_str_concat.exit.thread.i, %archx_str_concat.exit.i, %do_free.i.i1893, %archx_str_concat.exit194.thread.i, %archx_str_concat.exit194.thread895.i, %archx_str_concat.exit194.i, %do_free.i67.i, %archx_str_concat.exit244.thread.i, %archx_str_concat.exit244.thread906.i, %archx_str_concat.exit244.i, %do_free.i78.i, %archx_str_concat.exit294.thread.i, %archx_str_concat.exit294.thread917.i, %archx_str_concat.exit294.i, %do_free.i89.i, %v.2.i807.i, %do_free.i.i813.i, %archx_enum_drop_Shape.exit828.i
  %dst.sroa.5.0.i2054 = phi i64 [ %t132.unpack58.unpack61, %archx_enum_drop_Shape.exit828.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit.thread.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit.i ], [ %t132.unpack58.unpack61, %do_free.i.i1893 ], [ %t132.unpack58.unpack61, %archx_str_concat.exit194.thread.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit194.i ], [ %t132.unpack58.unpack61, %do_free.i67.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit244.thread.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit244.i ], [ %t132.unpack58.unpack61, %do_free.i78.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit294.thread.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit294.i ], [ %t132.unpack58.unpack61, %do_free.i89.i ], [ %t3.fca.1.extract.i, %v.2.i807.i ], [ %t3.fca.1.extract.i, %do_free.i.i813.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit194.thread895.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit244.thread906.i ], [ %t132.unpack58.unpack61, %archx_str_concat.exit294.thread917.i ]
  %dst.sroa.2.0.i2052 = phi i64 [ %t132.unpack58.unpack, %archx_enum_drop_Shape.exit828.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit.thread.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit.i ], [ %t132.unpack58.unpack, %do_free.i.i1893 ], [ %t132.unpack58.unpack, %archx_str_concat.exit194.thread.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit194.i ], [ %t132.unpack58.unpack, %do_free.i67.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit244.thread.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit244.i ], [ %t132.unpack58.unpack, %do_free.i78.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit294.thread.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit294.i ], [ %t132.unpack58.unpack, %do_free.i89.i ], [ %t3.fca.0.extract.i, %v.2.i807.i ], [ %t3.fca.0.extract.i, %do_free.i.i813.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit194.thread895.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit244.thread906.i ], [ %t132.unpack58.unpack, %archx_str_concat.exit294.thread917.i ]
  %common.ret.op.i1882 = phi %ArchxStr [ { i64 8390326386350358533, i64 121 }, %archx_enum_drop_Shape.exit828.i ], [ { i64 7454127449735954445, i64 ptrtoint (ptr @.str.0 to i64) }, %archx_str_concat.exit.thread.i ], [ %ls1.i.i1889, %archx_str_concat.exit.i ], [ %ls1.i.i1889, %do_free.i.i1893 ], [ { i64 7165905831022559239, i64 3827052 }, %archx_str_concat.exit194.thread.i ], [ %common.ret.op.i186.i, %archx_str_concat.exit194.i ], [ %common.ret.op.i186.i, %do_free.i67.i ], [ { i64 7022643932689334279, i64 3827058 }, %archx_str_concat.exit244.thread.i ], [ %common.ret.op.i227.i, %archx_str_concat.exit244.i ], [ %common.ret.op.i227.i, %do_free.i78.i ], [ { i64 8386658471394672645, i64 58 }, %archx_str_concat.exit294.thread.i ], [ %common.ret.op.i277.i, %archx_str_concat.exit294.i ], [ %common.ret.op.i277.i, %do_free.i89.i ], [ %common.ret.op.i495853.i, %v.2.i807.i ], [ %common.ret.op.i495853.i, %do_free.i.i813.i ], [ %common.ret.op.i186899.i, %archx_str_concat.exit194.thread895.i ], [ %common.ret.op.i227910.i, %archx_str_concat.exit244.thread906.i ], [ %common.ret.op.i277921.i, %archx_str_concat.exit294.thread917.i ]
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i247.sroa.6.sroa.5.sroa.0.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i197.sroa.6.sroa.5.sroa.0.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6.sroa.5.sroa.0.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %tmp.i1908)
  %w0.i1909 = extractvalue %ArchxStr %common.ret.op.i1882, 0
  %w1.i1910 = extractvalue %ArchxStr %common.ret.op.i1882, 1
  %len.i1911 = and i64 %w0.i1909, 4294967295
  %short.i1912 = icmp ult i64 %len.i1911, 13
  br i1 %short.i1912, label %emit.i1933, label %emit.thread.i1913

emit.thread.i1913:                                ; preds = %archx_fn_14_enums_matching_14_describe_shape.exit
  %raw.i1914 = and i64 %w1.i1910, -4
  %lptr.i1915 = inttoptr i64 %raw.i1914 to ptr
  br label %chk_nul.i1916

emit.i1933:                                       ; preds = %archx_fn_14_enums_matching_14_describe_shape.exit
  %p4.i1934 = lshr i64 %w0.i1909, 32
  %p4_32.i1935 = trunc i64 %p4.i1934 to i32
  store i32 %p4_32.i1935, ptr %tmp.i1908, align 4
  store i64 %w1.i1910, ptr %tmp4.i1936, align 4
  %pos.not.i1937 = icmp eq i64 %len.i1911, 0
  br i1 %pos.not.i1937, label %do_nl.i1928, label %chk_nul.i1916

chk_nul.i1916:                                    ; preds = %emit.i1933, %emit.thread.i1913
  %data3.i1917 = phi ptr [ %lptr.i1915, %emit.thread.i1913 ], [ %tmp.i1908, %emit.i1933 ]
  %nul.i1918 = call ptr @memchr(ptr nonnull %data3.i1917, i32 0, i64 %len.i1911)
  %has_nul.not.i1919 = icmp eq ptr %nul.i1918, null
  br i1 %has_nul.not.i1919, label %fast_printf.i1930, label %byte_loop.i1920

fast_printf.i1930:                                ; preds = %chk_nul.i1916
  %len32.i1931 = trunc i64 %w0.i1909 to i32
  %np.i1932 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.pstr.nl, i32 %len32.i1931, ptr nonnull %data3.i1917)
  br label %archx_str_print.exit1938

byte_loop.i1920:                                  ; preds = %chk_nul.i1916, %byte_loop.i1920
  %bi.i1921 = phi i64 [ %bnext.i1926, %byte_loop.i1920 ], [ 0, %chk_nul.i1916 ]
  %bp.i1922 = getelementptr inbounds i8, ptr %data3.i1917, i64 %bi.i1921
  %ch8.i1923 = load i8, ptr %bp.i1922, align 1
  %ch32.i1924 = zext i8 %ch8.i1923 to i32
  %pc.i1925 = call i32 @putchar(i32 %ch32.i1924)
  %bnext.i1926 = add nuw nsw i64 %bi.i1921, 1
  %exitcond.not.i1927 = icmp eq i64 %bnext.i1926, %len.i1911
  br i1 %exitcond.not.i1927, label %do_nl.i1928, label %byte_loop.i1920

do_nl.i1928:                                      ; preds = %byte_loop.i1920, %emit.i1933
  %nc.i1929 = call i32 @putchar(i32 10)
  br label %archx_str_print.exit1938

archx_str_print.exit1938:                         ; preds = %fast_printf.i1930, %do_nl.i1928
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %tmp.i1908)
  %tag.i356 = and i64 %w1.i1910, 1
  %owned.not.i357 = icmp eq i64 %tag.i356, 0
  %or.cond2095 = select i1 %short.i1912, i1 true, i1 %owned.not.i357
  br i1 %or.cond2095, label %archx_str_drop.exit361, label %do_free.i358

do_free.i358:                                     ; preds = %archx_str_print.exit1938
  %raw.i359 = and i64 %w1.i1910, -2
  %ptr.i360 = inttoptr i64 %raw.i359 to ptr
  call void @free(ptr %ptr.i360)
  br label %archx_str_drop.exit361

archx_str_drop.exit361:                           ; preds = %archx_str_print.exit1938, %do_free.i358
  %t138 = add nuw nsw i64 %foreach.idx.127.02159, 1
  %exitcond.not = icmp eq i64 %t138, 6
  br i1 %exitcond.not, label %archx_vec_drop_U5_Shape.exit, label %foreach.body.14

archx_vec_drop_U5_Shape.exit:                     ; preds = %archx_str_drop.exit361
  call void @free(ptr nonnull %t112)
  br i1 %cond.i1871, label %v.2.i1946, label %archx_region_release_from.exit

v.2.i1946:                                        ; preds = %archx_vec_drop_U5_Shape.exit
  %len.i.i1947 = and i64 %dst.sroa.2.0.i2052, 4294967295
  %long.i.i1948 = icmp ult i64 %len.i.i1947, 13
  %tag.i.i1949 = and i64 %dst.sroa.5.0.i2054, 1
  %owned.not.i.i1950 = icmp eq i64 %tag.i.i1949, 0
  %or.cond.i1951 = select i1 %long.i.i1948, i1 true, i1 %owned.not.i.i1950
  br i1 %or.cond.i1951, label %archx_region_release_from.exit, label %do_free.i.i1952

do_free.i.i1952:                                  ; preds = %v.2.i1946
  %raw.i.i1953 = and i64 %dst.sroa.5.0.i2054, -2
  %ptr.i.i1954 = inttoptr i64 %raw.i.i1953 to ptr
  call void @free(ptr %ptr.i.i1954)
  br label %archx_region_release_from.exit

archx_region_release_from.exit:                   ; preds = %archx_vec_drop_U5_Shape.exit, %v.2.i1946, %do_free.i.i1952
  call void @free(ptr %t0)
  ret i32 0
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_bounds_fail(i64 %idx) unnamed_addr #1 {
entry:
  %c = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.err.bounds, i64 %idx, i64 5)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_oom_fail() unnamed_addr #1 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.1)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #2

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #3

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #4

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #5

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare ptr @memchr(ptr nocapture, i32, i64) local_unnamed_addr #6

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) local_unnamed_addr #2

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #1

; Function Attrs: nofree nounwind
define private fastcc i64 @archx_fmt_float_buf(double %x, ptr nocapture %buf) unnamed_addr #2 {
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
  br i1 %9, label %middle.block337, label %vector.body347, !llvm.loop !25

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
  br i1 %12, label %vec.epilog.middle.block354, label %vec.epilog.vector.body365, !llvm.loop !28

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
  br i1 %exitcond176.not, label %qdone, label %qbody, !llvm.loop !29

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
  br i1 %20, label %middle.block301, label %vector.body311, !llvm.loop !30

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
  br i1 %27, label %vec.epilog.middle.block320, label %vec.epilog.vector.body331, !llvm.loop !31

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
  br i1 %exitcond177.not, label %ldone, label %lbody, !llvm.loop !32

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
  br i1 %37, label %middle.block271, label %vector.body281, !llvm.loop !33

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
  br i1 %41, label %vec.epilog.middle.block286, label %vec.epilog.vector.body297, !llvm.loop !34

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
  br i1 %exitcond179.not, label %cadd1, label %c9body, !llvm.loop !35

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
  br i1 %51, label %middle.block231, label %vector.body241, !llvm.loop !36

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
  br i1 %57, label %vec.epilog.middle.block251, label %vec.epilog.vector.body263, !llvm.loop !37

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
  br i1 %sub_hmore, label %hibody, label %cmp_main, !llvm.loop !38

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
  br i1 %68, label %middle.block370, label %vector.body380, !llvm.loop !39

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
  br i1 %exitcond181.not, label %em_exp, label %edbody, !llvm.loop !40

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
  br i1 %86, label %middle.block, label %vector.body, !llvm.loop !41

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
  br i1 %93, label %vec.epilog.middle.block, label %vec.epilog.vector.body, !llvm.loop !42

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
  br i1 %exitcond162.not, label %dot_done, label %scan_dot_body, !llvm.loop !43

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
declare noundef i32 @sprintf(ptr noalias nocapture noundef writeonly, ptr nocapture noundef readonly, ...) local_unnamed_addr #2

; Function Attrs: mustprogress nofree nounwind willreturn
declare double @strtod(ptr nocapture readonly, ptr nocapture writeonly) local_unnamed_addr #7

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: write)
declare void @llvm.assume(i1 noundef) #8

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #2

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.fabs.f64(double) #9

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #10

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #10

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smax.i64(i64, i64) #9

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #11

attributes #0 = { nounwind }
attributes #1 = { cold noreturn nounwind }
attributes #2 = { nofree nounwind }
attributes #3 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #4 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" }
attributes #5 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #6 = { mustprogress nofree nounwind willreturn memory(argmem: read) }
attributes #7 = { mustprogress nofree nounwind willreturn }
attributes #8 = { nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: write) }
attributes #9 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #10 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #11 = { nocallback nofree nounwind willreturn memory(argmem: write) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"archx_fn_14_enums_matching_11_min_max_sum", !"value", !"%t35", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"19", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!5 = !{!"function", !"archx_fn_14_enums_matching_7_find_gt", !"value", !"%t13", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"29", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!6 = !{!"function", !"main", !"value", !"%t0", !"kind", !"aligned", !"site", !"allocation", !"line", !"52", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!7 = !{!"function", !"main", !"value", !"%t0", !"kind", !"noalias", !"site", !"allocation", !"line", !"52", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!8 = !{!"function", !"main", !"value", !"%t0", !"kind", !"nonnull", !"site", !"allocation", !"line", !"52", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!9 = !{!"function", !"main", !"value", !"%t112", !"kind", !"aligned", !"site", !"allocation", !"line", !"70", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!10 = !{!"function", !"main", !"value", !"%t112", !"kind", !"noalias", !"site", !"allocation", !"line", !"70", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!11 = !{!"function", !"main", !"value", !"%t112", !"kind", !"nonnull", !"site", !"allocation", !"line", !"70", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!12 = !{!"function", !"main", !"value", !"%t138", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"78", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!13 = !{!"function", !"archx_vec_drop_U5_Shape", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!14 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!15 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!16 = !{!"function", !"archx_str_print", !"value", !"%bnext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64"}
!17 = !{!"function", !"archx_str_concat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64"}
!18 = !{!"function", !"archx_str_concat", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!19 = !{!"function", !"archx_str_from_slice", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_from_slice: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!20 = !{!"function", !"archx_fmt_float_buf", !"value", !"%iv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!21 = !{!"function", !"archx_fmt_float_buf", !"value", !"%dv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!22 = !{!"function", !"archx_fmt_float_buf", !"value", !"%kv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!23 = !{!"function", !"archx_fmt_float_buf", !"value", !"%adn1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!24 = !{!"function", !"archx_fmt_float_buf", !"value", !"%adn2", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!25 = distinct !{!25, !26, !27}
!26 = !{!"llvm.loop.isvectorized", i32 1}
!27 = !{!"llvm.loop.unroll.runtime.disable"}
!28 = distinct !{!28, !26, !27}
!29 = distinct !{!29, !27, !26}
!30 = distinct !{!30, !26, !27}
!31 = distinct !{!31, !26, !27}
!32 = distinct !{!32, !27, !26}
!33 = distinct !{!33, !26, !27}
!34 = distinct !{!34, !26, !27}
!35 = distinct !{!35, !27, !26}
!36 = distinct !{!36, !26, !27}
!37 = distinct !{!37, !26, !27}
!38 = distinct !{!38, !27, !26}
!39 = distinct !{!39, !26, !27}
!40 = distinct !{!40, !27, !26}
!41 = distinct !{!41, !26, !27}
!42 = distinct !{!42, !26, !27}
!43 = distinct !{!43, !27, !26}
