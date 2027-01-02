; ModuleID = '/tmp/bench_dict.ll'
source_filename = "dict_bench.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%ArchxRegion = type { ptr, ptr, ptr, ptr }
%ArchxStr = type { i64, i64 }
%ArchxDictHdr = type { i64, i64, i64, ptr, ptr, ptr, ptr, i64 }

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.0 = private unnamed_addr constant [18 x i8] c"missing_token_xyz\00", align 4
@.str.1 = private unnamed_addr constant [18 x i8] c"identifier_token_\00", align 4
@.fmt.i64s = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8
@str = private unnamed_addr constant [38 x i8] c"archx runtime panic: integer overflow\00", align 1
@str.1 = private unnamed_addr constant [35 x i8] c"archx runtime panic: out of memory\00", align 1
@str.2 = private unnamed_addr constant [57 x i8] c"archx runtime panic: KeyError: key not found in dict/set\00", align 1

; Function Attrs: nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %func.region.i = alloca %ArchxRegion, align 8
  %sso.i.i80 = alloca [16 x i8], align 8
  %buf.i81 = alloca [32 x i8], align 8
  %sso.i.i = alloca [16 x i8], align 8
  %buf.i = alloca [32 x i8], align 8
  %btmp.i30 = alloca [12 x i8], align 4
  %btmp.i = alloca [12 x i8], align 4
  %out_sso.i.sroa.6 = alloca i64, align 8
  %btmp4.i74 = getelementptr inbounds i8, ptr %btmp.i30, i64 4
  %btmp4.i = getelementptr inbounds i8, ptr %btmp.i, i64 4
  %sso.i.i80.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i80, i64 4
  %sso.i.i80.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i80, i64 8
  %sso.i.i.4.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i, i64 4
  %sso.i.i.8.sroa_idx = getelementptr inbounds i8, ptr %sso.i.i, i64 8
  br label %mod.ok.5

mod.ok.5:                                         ; preds = %entry, %for.step.2
  %for.i.5.0201 = phi i64 [ 0, %entry ], [ %t114, %for.step.2 ]
  %var.vocab.4.sroa.13.0199 = phi i64 [ 0, %entry ], [ %var.vocab.4.sroa.13.3, %for.step.2 ]
  %var.vocab.4.sroa.26.0198 = phi ptr [ null, %entry ], [ %var.vocab.4.sroa.26.3, %for.step.2 ]
  %t15 = and i64 %for.i.5.0201, 1
  %t23 = icmp eq i64 %t15, 0
  br i1 %t23, label %if.then.6, label %if.else.7

if.then.6:                                        ; preds = %mod.ok.5
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i)
  %n32.i = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %for.i.5.0201)
  %len.i78 = sext i32 %n32.i to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i)
  %z.i.i = icmp slt i32 %n32.i, 1
  br i1 %z.i.i, label %archx_str_from_int.exit, label %chk_sso.i.i

oom.i.i:                                          ; preds = %alloc_heap.i.i
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i:                                      ; preds = %if.then.6
  %short.i.i = icmp ult i32 %n32.i, 13
  br i1 %short.i.i, label %pack_sso.i.i, label %alloc_heap.i.i

pack_sso.i.i:                                     ; preds = %chk_sso.i.i
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i, i8 0, i64 16, i1 false)
  store i32 %n32.i, ptr %sso.i.i, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i.4.sroa_idx, ptr nonnull align 8 %buf.i, i64 %len.i78, i1 false)
  %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i = load i64, ptr %sso.i.i, align 8
  %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i = load i64, ptr %sso.i.i.8.sroa_idx, align 8
  %ss0.i.i = insertvalue %ArchxStr poison, i64 %sso.i.i.0.sso.i.i.0.sso.i.i.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i, 0
  %ss1.i.i = insertvalue %ArchxStr %ss0.i.i, i64 %sso.i.i.8.sso.i.i.8.sso.i.i.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i, 1
  br label %archx_str_from_int.exit

alloc_heap.i.i:                                   ; preds = %chk_sso.i.i
  %hp.i.i = tail call noalias align 16 ptr @malloc(i64 %len.i78)
  %hnull.i.i = icmp eq ptr %hp.i.i, null
  br i1 %hnull.i.i, label %oom.i.i, label %copy_long.i.i

copy_long.i.i:                                    ; preds = %alloc_heap.i.i
  %hp_i.i.i = ptrtoint ptr %hp.i.i to i64
  %htagged.i.i = or disjoint i64 %hp_i.i.i, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i, ptr nonnull align 8 %buf.i, i64 %len.i78, i1 false)
  %pref32.i.i = load i32, ptr %hp.i.i, align 16
  %pref64.i.i = zext i32 %pref32.i.i to i64
  %pref_sh.i.i = shl nuw i64 %pref64.i.i, 32
  %w0_out.i.i = or disjoint i64 %pref_sh.i.i, %len.i78
  %ls0.i.i = insertvalue %ArchxStr poison, i64 %w0_out.i.i, 0
  %ls1.i.i = insertvalue %ArchxStr %ls0.i.i, i64 %htagged.i.i, 1
  br label %archx_str_from_int.exit

archx_str_from_int.exit:                          ; preds = %if.then.6, %pack_sso.i.i, %copy_long.i.i
  %common.ret.op.i.i = phi %ArchxStr [ %ss1.i.i, %pack_sso.i.i ], [ %ls1.i.i, %copy_long.i.i ], [ zeroinitializer, %if.then.6 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  %bw0.i = extractvalue %ArchxStr %common.ret.op.i.i, 0
  %bw1.i = extractvalue %ArchxStr %common.ret.op.i.i, 1
  %blen.i = and i64 %bw0.i, 4294967295
  %bz.i = icmp eq i64 %blen.i, 0
  br i1 %bz.i, label %archx_str_concat.exit, label %calc_tot.i

calc_tot.i:                                       ; preds = %archx_str_from_int.exit
  %tot.i = add nuw nsw i64 %blen.i, 4
  %too_big.i = icmp ugt i64 %blen.i, 2147483643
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
  store i64 %bw1.i, ptr %btmp4.i, align 4
  %fits_sso.i = icmp ult i64 %blen.i, 9
  br i1 %fits_sso.i, label %build_sso.i, label %alloc_heap.i

build_sso.i:                                      ; preds = %build.i
  store i64 0, ptr %out_sso.i.sroa.6, align 8
  %out_sso.i.sroa.0.4.insert.insert = or disjoint i64 %tot.i, 6875711800118083584
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %out_sso.i.sroa.6, ptr nonnull align 4 %btmp.i, i64 %blen.i, i1 false)
  %out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.8.rw1.i = load i64, ptr %out_sso.i.sroa.6, align 8
  %rs0.i = insertvalue %ArchxStr poison, i64 %out_sso.i.sroa.0.4.insert.insert, 0
  %rs1.i = insertvalue %ArchxStr %rs0.i, i64 %out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.0.out_sso.i.sroa.6.8.rw1.i, 1
  br label %archx_str_concat.exit

alloc_heap.i:                                     ; preds = %build.i.thread, %build.i
  %bptr.i289 = phi ptr [ %blptr.i, %build.i.thread ], [ %btmp.i, %build.i ]
  %hp.i = tail call noalias align 16 ptr @malloc(i64 %tot.i)
  %hnull.i = icmp eq ptr %hp.i, null
  br i1 %hnull.i, label %oom.i, label %copy_long.i

copy_long.i:                                      ; preds = %alloc_heap.i
  %hp_i.i = ptrtoint ptr %hp.i to i64
  %htagged.i = or disjoint i64 %hp_i.i, 1
  store i32 1600876404, ptr %hp.i, align 16
  %dst_b.i = getelementptr inbounds i8, ptr %hp.i, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %dst_b.i, ptr nonnull align 1 %bptr.i289, i64 %blen.i, i1 false)
  %w0_out.i = or disjoint i64 %tot.i, 6875711800118083584
  %ls0.i = insertvalue %ArchxStr poison, i64 %w0_out.i, 0
  %ls1.i = insertvalue %ArchxStr %ls0.i, i64 %htagged.i, 1
  br label %archx_str_concat.exit

archx_str_concat.exit:                            ; preds = %archx_str_from_int.exit, %build_sso.i, %copy_long.i
  %common.ret.op.i = phi %ArchxStr [ %rs1.i, %build_sso.i ], [ %ls1.i, %copy_long.i ], [ { i64 6875711800118083588, i64 0 }, %archx_str_from_int.exit ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %out_sso.i.sroa.6)
  %t31 = icmp slt i64 %var.vocab.4.sroa.13.0199, 0
  %t33 = tail call i64 @llvm.abs.i64(i64 %var.vocab.4.sroa.13.0199, i1 true)
  %t34.not = icmp ult i64 %for.i.5.0201, %t33
  br i1 %t34.not, label %push.store.10, label %push.calc.12

push.calc.12:                                     ; preds = %archx_str_concat.exit
  %t36 = icmp eq i64 %var.vocab.4.sroa.13.0199, 0
  %t37 = shl nuw i64 %t33, 1
  %0 = tail call i64 @llvm.smin.i64(i64 %t37, i64 140737488355328)
  %t40 = select i1 %t36, i64 4, i64 %0
  %1 = add i64 %t40, -576460752303423488
  %t43 = icmp ult i64 %1, -1152921504606846976
  br i1 %t43, label %mul.oom.13, label %mul.ok.14

mul.oom.13:                                       ; preds = %push.calc.12
  tail call fastcc void @archx_oom_fail()
  unreachable

mul.ok.14:                                        ; preds = %push.calc.12
  %t42 = shl nsw i64 %t40, 4
  %t45 = tail call i64 @llvm.umax.i64(i64 %t42, i64 1)
  br i1 %t31, label %mul.ok.18, label %push.grow.from_heap.16

mul.ok.18:                                        ; preds = %mul.ok.14
  %t51 = tail call noalias align 16 ptr @malloc(i64 %t45)
  %t52 = icmp eq ptr %t51, null
  br i1 %t52, label %alloc.oom.20, label %push.reg.copy.21

alloc.oom.20:                                     ; preds = %mul.ok.18
  tail call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.21:                                 ; preds = %mul.ok.18
  %t47 = shl nuw nsw i64 %for.i.5.0201, 4
  %t50 = tail call i64 @llvm.umax.i64(i64 %t47, i64 1)
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t51, ptr noundef nonnull align 8 dereferenceable(1) %var.vocab.4.sroa.26.0198, i64 %t50, i1 false)
  br label %push.store.10

push.grow.from_heap.16:                           ; preds = %mul.ok.14
  %t57 = tail call align 16 ptr @realloc(ptr %var.vocab.4.sroa.26.0198, i64 %t45)
  %t58 = icmp eq ptr %t57, null
  br i1 %t58, label %realloc.oom.24, label %push.store.10

realloc.oom.24:                                   ; preds = %push.grow.from_heap.16
  tail call fastcc void @archx_oom_fail()
  unreachable

push.store.10:                                    ; preds = %push.grow.from_heap.16, %push.reg.copy.21, %archx_str_concat.exit
  %var.vocab.4.sroa.26.1 = phi ptr [ %var.vocab.4.sroa.26.0198, %archx_str_concat.exit ], [ %t51, %push.reg.copy.21 ], [ %t57, %push.grow.from_heap.16 ]
  %var.vocab.4.sroa.13.1 = phi i64 [ %var.vocab.4.sroa.13.0199, %archx_str_concat.exit ], [ %t40, %push.reg.copy.21 ], [ %t40, %push.grow.from_heap.16 ]
  %t64 = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.1, i64 %for.i.5.0201
  %t26.elt = extractvalue %ArchxStr %common.ret.op.i, 0
  store i64 %t26.elt, ptr %t64, align 8
  %t64.repack16 = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.1, i64 %for.i.5.0201, i32 1
  %t26.elt17 = extractvalue %ArchxStr %common.ret.op.i, 1
  store i64 %t26.elt17, ptr %t64.repack16, align 8
  %long.i = icmp ult i64 %blen.i, 13
  %tag.i = and i64 %bw1.i, 1
  %owned.not.i = icmp eq i64 %tag.i, 0
  %or.cond = select i1 %long.i, i1 true, i1 %owned.not.i
  br i1 %or.cond, label %for.step.2, label %for.step.2.sink.split

if.else.7:                                        ; preds = %mod.ok.5
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %buf.i81)
  %n32.i82 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull dereferenceable(1) %buf.i81, ptr nonnull dereferenceable(1) @.fmt.i64s, i64 %for.i.5.0201)
  %len.i83 = sext i32 %n32.i82 to i64
  call void @llvm.lifetime.start.p0(i64 16, ptr nonnull %sso.i.i80)
  %z.i.i84 = icmp slt i32 %n32.i82, 1
  br i1 %z.i.i84, label %archx_str_from_int.exit108, label %chk_sso.i.i85

oom.i.i100:                                       ; preds = %alloc_heap.i.i87
  tail call fastcc void @archx_oom_fail()
  unreachable

chk_sso.i.i85:                                    ; preds = %if.else.7
  %short.i.i86 = icmp ult i32 %n32.i82, 13
  br i1 %short.i.i86, label %pack_sso.i.i101, label %alloc_heap.i.i87

pack_sso.i.i101:                                  ; preds = %chk_sso.i.i85
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %sso.i.i80, i8 0, i64 16, i1 false)
  store i32 %n32.i82, ptr %sso.i.i80, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso.i.i80.4.sroa_idx, ptr nonnull align 8 %buf.i81, i64 %len.i83, i1 false)
  %sso.i.i80.0.sso.i.i80.0.sso.i.i80.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i103 = load i64, ptr %sso.i.i80, align 8
  %sso.i.i80.8.sso.i.i80.8.sso.i.i80.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i105 = load i64, ptr %sso.i.i80.8.sroa_idx, align 8
  %ss0.i.i106 = insertvalue %ArchxStr poison, i64 %sso.i.i80.0.sso.i.i80.0.sso.i.i80.0.sso.i.0.sso.i.0.sso.0.sso.0.sso.0.sw0.i.i103, 0
  %ss1.i.i107 = insertvalue %ArchxStr %ss0.i.i106, i64 %sso.i.i80.8.sso.i.i80.8.sso.i.i80.8.sso.i.8.sso.i.8.sso.8.sso.8.sso.8.sw1.i.i105, 1
  br label %archx_str_from_int.exit108

alloc_heap.i.i87:                                 ; preds = %chk_sso.i.i85
  %hp.i.i88 = tail call noalias align 16 ptr @malloc(i64 %len.i83)
  %hnull.i.i89 = icmp eq ptr %hp.i.i88, null
  br i1 %hnull.i.i89, label %oom.i.i100, label %copy_long.i.i90

copy_long.i.i90:                                  ; preds = %alloc_heap.i.i87
  %hp_i.i.i91 = ptrtoint ptr %hp.i.i88 to i64
  %htagged.i.i92 = or disjoint i64 %hp_i.i.i91, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %hp.i.i88, ptr nonnull align 8 %buf.i81, i64 %len.i83, i1 false)
  %pref32.i.i93 = load i32, ptr %hp.i.i88, align 16
  %pref64.i.i94 = zext i32 %pref32.i.i93 to i64
  %pref_sh.i.i95 = shl nuw i64 %pref64.i.i94, 32
  %w0_out.i.i96 = or disjoint i64 %pref_sh.i.i95, %len.i83
  %ls0.i.i97 = insertvalue %ArchxStr poison, i64 %w0_out.i.i96, 0
  %ls1.i.i98 = insertvalue %ArchxStr %ls0.i.i97, i64 %htagged.i.i92, 1
  br label %archx_str_from_int.exit108

archx_str_from_int.exit108:                       ; preds = %if.else.7, %pack_sso.i.i101, %copy_long.i.i90
  %common.ret.op.i.i99 = phi %ArchxStr [ %ss1.i.i107, %pack_sso.i.i101 ], [ %ls1.i.i98, %copy_long.i.i90 ], [ zeroinitializer, %if.else.7 ]
  call void @llvm.lifetime.end.p0(i64 16, ptr nonnull %sso.i.i80)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %buf.i81)
  call void @llvm.lifetime.start.p0(i64 12, ptr nonnull %btmp.i30)
  %bw0.i32 = extractvalue %ArchxStr %common.ret.op.i.i99, 0
  %bw1.i33 = extractvalue %ArchxStr %common.ret.op.i.i99, 1
  %blen.i34 = and i64 %bw0.i32, 4294967295
  %bz.i35 = icmp eq i64 %blen.i34, 0
  br i1 %bz.i35, label %archx_str_concat.exit77, label %calc_tot.i36

calc_tot.i36:                                     ; preds = %archx_str_from_int.exit108
  %tot.i37 = add nuw nsw i64 %blen.i34, 17
  %too_big.i38 = icmp ugt i64 %blen.i34, 2147483630
  br i1 %too_big.i38, label %oom.i61, label %mat_a.i39

oom.i61:                                          ; preds = %alloc_heap.i47, %calc_tot.i36
  tail call fastcc void @archx_oom_fail()
  unreachable

mat_a.i39:                                        ; preds = %calc_tot.i36
  %bshort.i40 = icmp ult i64 %blen.i34, 13
  br i1 %bshort.i40, label %mat_b_short.i71, label %mat_b_long.i41

mat_b_short.i71:                                  ; preds = %mat_a.i39
  %bp4.i72 = lshr i64 %bw0.i32, 32
  %bp4_32.i73 = trunc i64 %bp4.i72 to i32
  store i32 %bp4_32.i73, ptr %btmp.i30, align 4
  store i64 %bw1.i33, ptr %btmp4.i74, align 4
  br label %alloc_heap.i47

mat_b_long.i41:                                   ; preds = %mat_a.i39
  %braw.i42 = and i64 %bw1.i33, -4
  %blptr.i43 = inttoptr i64 %braw.i42 to ptr
  br label %alloc_heap.i47

alloc_heap.i47:                                   ; preds = %mat_b_short.i71, %mat_b_long.i41
  %bptr.i45 = phi ptr [ %btmp.i30, %mat_b_short.i71 ], [ %blptr.i43, %mat_b_long.i41 ]
  %hp.i48 = tail call noalias align 16 ptr @malloc(i64 %tot.i37)
  %hnull.i49 = icmp eq ptr %hp.i48, null
  br i1 %hnull.i49, label %oom.i61, label %copy_long.i50

copy_long.i50:                                    ; preds = %alloc_heap.i47
  %hp_i.i51 = ptrtoint ptr %hp.i48 to i64
  %htagged.i52 = or disjoint i64 %hp_i.i51, 1
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(17) %hp.i48, ptr noundef nonnull align 4 dereferenceable(17) @.str.1, i64 17, i1 false)
  %dst_b.i53 = getelementptr inbounds i8, ptr %hp.i48, i64 17
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b.i53, ptr nonnull align 1 %bptr.i45, i64 %blen.i34, i1 false)
  %w0_out.i57 = or disjoint i64 %tot.i37, 7954874718954192896
  %ls0.i58 = insertvalue %ArchxStr poison, i64 %w0_out.i57, 0
  %ls1.i59 = insertvalue %ArchxStr %ls0.i58, i64 %htagged.i52, 1
  br label %archx_str_concat.exit77

archx_str_concat.exit77:                          ; preds = %archx_str_from_int.exit108, %copy_long.i50
  %common.ret.op.i60 = phi %ArchxStr [ %ls1.i59, %copy_long.i50 ], [ { i64 7954874718954192913, i64 ptrtoint (ptr @.str.1 to i64) }, %archx_str_from_int.exit108 ]
  call void @llvm.lifetime.end.p0(i64 12, ptr nonnull %btmp.i30)
  %t77 = icmp slt i64 %var.vocab.4.sroa.13.0199, 0
  %t79 = tail call i64 @llvm.abs.i64(i64 %var.vocab.4.sroa.13.0199, i1 true)
  %t80.not = icmp ult i64 %for.i.5.0201, %t79
  br i1 %t80.not, label %push.store.26, label %push.calc.28

push.calc.28:                                     ; preds = %archx_str_concat.exit77
  %t82 = icmp eq i64 %var.vocab.4.sroa.13.0199, 0
  %t83 = shl nuw i64 %t79, 1
  %2 = tail call i64 @llvm.smin.i64(i64 %t83, i64 140737488355328)
  %t86 = select i1 %t82, i64 4, i64 %2
  %3 = add i64 %t86, -576460752303423488
  %t89 = icmp ult i64 %3, -1152921504606846976
  br i1 %t89, label %mul.oom.29, label %mul.ok.30

mul.oom.29:                                       ; preds = %push.calc.28
  tail call fastcc void @archx_oom_fail()
  unreachable

mul.ok.30:                                        ; preds = %push.calc.28
  %t88 = shl nsw i64 %t86, 4
  %t91 = tail call i64 @llvm.umax.i64(i64 %t88, i64 1)
  br i1 %t77, label %mul.ok.34, label %push.grow.from_heap.32

mul.ok.34:                                        ; preds = %mul.ok.30
  %t97 = tail call noalias align 16 ptr @malloc(i64 %t91)
  %t98 = icmp eq ptr %t97, null
  br i1 %t98, label %alloc.oom.36, label %push.reg.copy.37

alloc.oom.36:                                     ; preds = %mul.ok.34
  tail call fastcc void @archx_oom_fail()
  unreachable

push.reg.copy.37:                                 ; preds = %mul.ok.34
  %t93 = shl nuw nsw i64 %for.i.5.0201, 4
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 16 dereferenceable(1) %t97, ptr noundef nonnull align 8 dereferenceable(1) %var.vocab.4.sroa.26.0198, i64 %t93, i1 false)
  br label %push.store.26

push.grow.from_heap.32:                           ; preds = %mul.ok.30
  %t103 = tail call align 16 ptr @realloc(ptr %var.vocab.4.sroa.26.0198, i64 %t91)
  %t104 = icmp eq ptr %t103, null
  br i1 %t104, label %realloc.oom.40, label %push.store.26

realloc.oom.40:                                   ; preds = %push.grow.from_heap.32
  tail call fastcc void @archx_oom_fail()
  unreachable

push.store.26:                                    ; preds = %push.grow.from_heap.32, %push.reg.copy.37, %archx_str_concat.exit77
  %var.vocab.4.sroa.26.2 = phi ptr [ %var.vocab.4.sroa.26.0198, %archx_str_concat.exit77 ], [ %t97, %push.reg.copy.37 ], [ %t103, %push.grow.from_heap.32 ]
  %var.vocab.4.sroa.13.2 = phi i64 [ %var.vocab.4.sroa.13.0199, %archx_str_concat.exit77 ], [ %t86, %push.reg.copy.37 ], [ %t86, %push.grow.from_heap.32 ]
  %t110 = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.2, i64 %for.i.5.0201
  %t72.elt = extractvalue %ArchxStr %common.ret.op.i60, 0
  store i64 %t72.elt, ptr %t110, align 8
  %t110.repack14 = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.2, i64 %for.i.5.0201, i32 1
  %t72.elt15 = extractvalue %ArchxStr %common.ret.op.i60, 1
  store i64 %t72.elt15, ptr %t110.repack14, align 8
  %long.i20 = icmp ult i64 %blen.i34, 13
  %tag.i23 = and i64 %bw1.i33, 1
  %owned.not.i24 = icmp eq i64 %tag.i23, 0
  %or.cond140 = select i1 %long.i20, i1 true, i1 %owned.not.i24
  br i1 %or.cond140, label %for.step.2, label %for.step.2.sink.split

for.step.2.sink.split:                            ; preds = %push.store.26, %push.store.10
  %bw1.i33.sink = phi i64 [ %bw1.i, %push.store.10 ], [ %bw1.i33, %push.store.26 ]
  %var.vocab.4.sroa.26.3.ph = phi ptr [ %var.vocab.4.sroa.26.1, %push.store.10 ], [ %var.vocab.4.sroa.26.2, %push.store.26 ]
  %var.vocab.4.sroa.13.3.ph = phi i64 [ %var.vocab.4.sroa.13.1, %push.store.10 ], [ %var.vocab.4.sroa.13.2, %push.store.26 ]
  %raw.i26 = and i64 %bw1.i33.sink, -2
  %ptr.i27 = inttoptr i64 %raw.i26 to ptr
  tail call void @free(ptr %ptr.i27)
  br label %for.step.2

for.step.2:                                       ; preds = %for.step.2.sink.split, %push.store.26, %push.store.10
  %var.vocab.4.sroa.26.3 = phi ptr [ %var.vocab.4.sroa.26.1, %push.store.10 ], [ %var.vocab.4.sroa.26.2, %push.store.26 ], [ %var.vocab.4.sroa.26.3.ph, %for.step.2.sink.split ]
  %var.vocab.4.sroa.13.3 = phi i64 [ %var.vocab.4.sroa.13.1, %push.store.10 ], [ %var.vocab.4.sroa.13.2, %push.store.26 ], [ %var.vocab.4.sroa.13.3.ph, %for.step.2.sink.split ]
  %t114 = add nuw nsw i64 %for.i.5.0201, 1
  %exitcond.not = icmp eq i64 %t114, 1024
  br i1 %exitcond.not, label %for.end.3, label %mod.ok.5

for.end.3:                                        ; preds = %for.step.2
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %func.region.i)
  %.fca.1.gep.i = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 1
  %.fca.2.gep.i = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 2
  %.fca.3.gep.i = getelementptr inbounds %ArchxRegion, ptr %func.region.i, i64 0, i32 3
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %func.region.i, i8 0, i64 32, i1 false)
  br label %for.body.1.i

for.body.1.i:                                     ; preds = %for.body.1.i.backedge, %for.end.3
  %end.i.i.i = phi ptr [ null, %for.end.3 ], [ %end.i.i.i.be, %for.body.1.i.backedge ]
  %cur.i.i.i = phi ptr [ null, %for.end.3 ], [ %cur.i.i.i.be, %for.body.1.i.backedge ]
  %var.str_checksum.0.0609.i = phi i64 [ 0, %for.end.3 ], [ %var.str_checksum.0.3.lcssa654.i, %for.body.1.i.backedge ]
  %for.r.4.0608.i = phi i64 [ 0, %for.end.3 ], [ %for.r.4.0608.i.be, %for.body.1.i.backedge ]
  %cur_i.i.i.i = ptrtoint ptr %cur.i.i.i to i64
  %end_i.i.i.i = ptrtoint ptr %end.i.i.i to i64
  %rem.i.i.i = sub i64 %end_i.i.i.i, %cur_i.i.i.i
  %fits.not.i.i.i = icmp slt i64 %rem.i.i.i, 64
  br i1 %fits.not.i.i.i, label %fallback.i.i.i, label %fast.i.i.i

fast.i.i.i:                                       ; preds = %for.body.1.i
  %next.i.i.i = getelementptr inbounds i8, ptr %cur.i.i.i, i64 64
  store ptr %next.i.i.i, ptr %func.region.i, align 8
  br label %for.fast.body.5.i.preheader

fallback.i.i.i:                                   ; preds = %for.body.1.i
  %res.i.i.i = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr nonnull %func.region.i, i64 64)
  %.pre.i.i = ptrtoint ptr %res.i.i.i to i64
  br label %for.fast.body.5.i.preheader

for.fast.body.5.i.preheader:                      ; preds = %fast.i.i.i, %fallback.i.i.i
  %rpi.pre-phi.i.i = phi i64 [ %cur_i.i.i.i, %fast.i.i.i ], [ %.pre.i.i, %fallback.i.i.i ]
  %common.ret.op.i.i.i = phi ptr [ %cur.i.i.i, %fast.i.i.i ], [ %res.i.i.i, %fallback.i.i.i ]
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(64) %common.ret.op.i.i.i, i8 0, i64 64, i1 false)
  %r_reg_gep.i.i = getelementptr inbounds %ArchxDictHdr, ptr %common.ret.op.i.i.i, i64 0, i32 3
  store ptr %func.region.i, ptr %r_reg_gep.i.i, align 8
  %r_meta_gep.i.i = getelementptr inbounds %ArchxDictHdr, ptr %common.ret.op.i.i.i, i64 0, i32 7
  store i64 34359742465, ptr %r_meta_gep.i.i, align 8
  %rtag.i.i = or disjoint i64 %rpi.pre-phi.i.i, 2
  %t24.i = and i64 %rpi.pre-phi.i.i, -4
  %t25.i = inttoptr i64 %t24.i to ptr
  %t26.i = getelementptr inbounds %ArchxDictHdr, ptr %t25.i, i64 0, i32 6
  br label %for.fast.body.5.i

for.fast.body.5.i:                                ; preds = %for.fast.body.5.i.preheader, %for.fast.body.5.i
  %for.i.10.0563.i = phi i64 [ %t30.i, %for.fast.body.5.i ], [ 0, %for.fast.body.5.i.preheader ]
  %t19.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.3, i64 %for.i.10.0563.i
  %t20.unpack.i = load i64, ptr %t19.i, align 8
  %4 = insertvalue %ArchxStr poison, i64 %t20.unpack.i, 0
  %t20.elt34.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.3, i64 %for.i.10.0563.i, i32 1
  %t20.unpack35.i = load i64, ptr %t20.elt34.i, align 8
  %t2036.i = insertvalue %ArchxStr %4, i64 %t20.unpack35.i, 1
  %t21.i = call fastcc i64 @archx_dict_upsert_str(i64 %rtag.i.i, %ArchxStr %t2036.i)
  %t27.i = load ptr, ptr %t26.i, align 8
  %t28.i = getelementptr inbounds i64, ptr %t27.i, i64 %t21.i
  store i64 1, ptr %t28.i, align 8
  %t30.i = add nuw nsw i64 %for.i.10.0563.i, 1
  %exitcond628.not.i = icmp eq i64 %t30.i, 1024
  br i1 %exitcond628.not.i, label %for.end.10.i, label %for.fast.body.5.i

for.end.10.i:                                     ; preds = %for.fast.body.5.i
  %t60.i = mul nuw nsw i64 %for.r.4.0608.i, 19
  %is_z.i.i.i.i = icmp eq i64 %t24.i, 0
  %ctrl_p.i.i.i.i = getelementptr inbounds %ArchxDictHdr, ptr %t25.i, i64 0, i32 4
  %mask_p.i.i.i.i = getelementptr inbounds %ArchxDictHdr, ptr %t25.i, i64 0, i32 2
  %keys_p.i.i.i.i = getelementptr inbounds %ArchxDictHdr, ptr %t25.i, i64 0, i32 5
  br label %nidx.ok.24.i

for.cond.33.preheader.i:                          ; preds = %archx_str_drop.exit.i
  %t129.i = mul nuw nsw i64 %for.r.4.0608.i, 7
  br label %nidx.ok.44.i

nidx.ok.24.i:                                     ; preds = %for.end.10.i, %archx_str_drop.exit.i
  %for.step.53.0574.i = phi i64 [ 0, %for.end.10.i ], [ %t121.i, %archx_str_drop.exit.i ]
  %t58.i = mul nuw nsw i64 %for.step.53.0574.i, 73
  %t63.i = add nuw nsw i64 %t58.i, %t60.i
  %t71.i = and i64 %t63.i, 1023
  %t85.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.3, i64 %t71.i
  %t86.unpack.i = load i64, ptr %t85.i, align 8
  %5 = insertvalue %ArchxStr poison, i64 %t86.unpack.i, 0
  %t86.elt31.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.3, i64 %t71.i, i32 1
  %t86.unpack32.i = load i64, ptr %t86.elt31.i, align 8
  %t8633.i = insertvalue %ArchxStr %5, i64 %t86.unpack32.i, 1
  %len.i490.i = and i64 %t86.unpack.i, 4294967295
  %long.i491.i = icmp ult i64 %len.i490.i, 13
  %tag.i493.i = and i64 %t86.unpack32.i, 3
  %owned.not.i494.i = icmp eq i64 %tag.i493.i, 0
  %or.cond.i = select i1 %long.i491.i, i1 true, i1 %owned.not.i494.i
  br i1 %or.cond.i, label %archx_str_clone.exit.i, label %dup_heap.i.i

dup_heap.i.i:                                     ; preds = %nidx.ok.24.i
  %dst.i.i = call noalias align 16 ptr @malloc(i64 %len.i490.i)
  %isnull.i.i = icmp eq ptr %dst.i.i, null
  br i1 %isnull.i.i, label %oom.i.i112, label %copy.i.i

oom.i.i112:                                       ; preds = %dup_heap.i.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i.i:                                         ; preds = %dup_heap.i.i
  %src_i.i.i = and i64 %t86.unpack32.i, -4
  %src.i.i = inttoptr i64 %src_i.i.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i.i, ptr nonnull align 4 %src.i.i, i64 %len.i490.i, i1 false)
  %dst_i.i.i = ptrtoint ptr %dst.i.i to i64
  %tagged.i.i = or disjoint i64 %dst_i.i.i, 1
  %out.i.i = insertvalue %ArchxStr %t8633.i, i64 %tagged.i.i, 1
  br label %archx_str_clone.exit.i

archx_str_clone.exit.i:                           ; preds = %copy.i.i, %nidx.ok.24.i
  %common.ret.op.i.i111 = phi %ArchxStr [ %out.i.i, %copy.i.i ], [ %t8633.i, %nidx.ok.24.i ]
  %w0.i.i.i.i = extractvalue %ArchxStr %common.ret.op.i.i111, 0
  %w1.i.i.i.i = extractvalue %ArchxStr %common.ret.op.i.i111, 1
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
  %6 = xor i64 %len.i.i.i.i, %s1.i10.i.i.i.i
  %x1.i11.i.i.i.i = xor i64 %6, %ax.i.i.i.i
  br label %archx_hash_str.exit.i.i.i

l_body.i.i.i.preheader.i:                         ; preds = %archx_str_clone.exit.i
  %raw.i.i.i.i = and i64 %w1.i.i.i.i, -4
  %ptr.i.i.i.i = inttoptr i64 %raw.i.i.i.i to ptr
  %seed.i.i.i.i = mul i64 %len.i.i.i.i, -7046029254386353131
  %7 = add nsw i64 %len.i.i.i.i, -8
  %8 = icmp ult i64 %7, 8
  br i1 %8, label %l_tail_cond.i.i.i.preheader.i.unr-lcssa, label %l_body.i.i.i.preheader.i.new

l_body.i.i.i.preheader.i.new:                     ; preds = %l_body.i.i.i.preheader.i
  %9 = lshr i64 %7, 3
  %10 = add nuw nsw i64 %9, 1
  %unroll_iter = and i64 %10, 4611686018427387902
  br label %l_body.i.i.i.i

l_tail_cond.i.i.i.preheader.i.unr-lcssa:          ; preds = %l_body.i.i.i.i, %l_body.i.i.i.preheader.i
  %acc_next.i.i.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.i.i.preheader.i ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx_next.i.i.i.i.lcssa.ph = phi i64 [ undef, %l_body.i.i.i.preheader.i ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %acc.i.i.i566.i.unr = phi i64 [ %seed.i.i.i.i, %l_body.i.i.i.preheader.i ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx.i.i.i565.i.unr = phi i64 [ 0, %l_body.i.i.i.preheader.i ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %11 = and i64 %7, 8
  %lcmp.mod.not.not = icmp eq i64 %11, 0
  br i1 %lcmp.mod.not.not, label %l_body.i.i.i.i.epil, label %l_tail_cond.i.i.i.preheader.i

l_body.i.i.i.i.epil:                              ; preds = %l_tail_cond.i.i.i.preheader.i.unr-lcssa
  %lp.i.i.i.i.epil = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %idx.i.i.i565.i.unr
  %lane.i.i.i.i.epil = load i64, ptr %lp.i.i.i.i.epil, align 4
  %lm.i.i.i.i.epil = mul i64 %lane.i.i.i.i.epil, -4417276706812531889
  %lx.i.i.i.i.epil = xor i64 %lm.i.i.i.i.epil, %acc.i.i.i566.i.unr
  %s1.i2.i.i.i.i.epil = lshr i64 %lx.i.i.i.i.epil, 30
  %x1.i3.i.i.i.i.epil = xor i64 %s1.i2.i.i.i.i.epil, %lx.i.i.i.i.epil
  %m1.i4.i.i.i.i.epil = mul i64 %x1.i3.i.i.i.i.epil, -4658895280553007687
  %s2.i5.i.i.i.i.epil = lshr i64 %m1.i4.i.i.i.i.epil, 27
  %x2.i6.i.i.i.i.epil = xor i64 %s2.i5.i.i.i.i.epil, %m1.i4.i.i.i.i.epil
  %m2.i7.i.i.i.i.epil = mul i64 %x2.i6.i.i.i.i.epil, -7723592293110705685
  %s3.i8.i.i.i.i.epil = lshr i64 %m2.i7.i.i.i.i.epil, 31
  %x3.i9.i.i.i.i.epil = xor i64 %s3.i8.i.i.i.i.epil, %m2.i7.i.i.i.i.epil
  %acc_next.i.i.i.i.epil = add i64 %x3.i9.i.i.i.i.epil, %idx.i.i.i565.i.unr
  %idx_next.i.i.i.i.epil = add nuw nsw i64 %idx.i.i.i565.i.unr, 8
  br label %l_tail_cond.i.i.i.preheader.i

l_tail_cond.i.i.i.preheader.i:                    ; preds = %l_tail_cond.i.i.i.preheader.i.unr-lcssa, %l_body.i.i.i.i.epil
  %acc_next.i.i.i.i.lcssa = phi i64 [ %acc_next.i.i.i.i.lcssa.ph, %l_tail_cond.i.i.i.preheader.i.unr-lcssa ], [ %acc_next.i.i.i.i.epil, %l_body.i.i.i.i.epil ]
  %idx_next.i.i.i.i.lcssa = phi i64 [ %idx_next.i.i.i.i.lcssa.ph, %l_tail_cond.i.i.i.preheader.i.unr-lcssa ], [ %idx_next.i.i.i.i.epil, %l_body.i.i.i.i.epil ]
  %tmore.i.i.i568.i = icmp ult i64 %idx_next.i.i.i.i.lcssa, %len.i.i.i.i
  br i1 %tmore.i.i.i568.i, label %l_tail_body.i.i.i.i.preheader, label %l_done.i.i.i.i

l_tail_body.i.i.i.i.preheader:                    ; preds = %l_tail_cond.i.i.i.preheader.i
  %12 = sub i64 %w0.i.i.i.i, %idx_next.i.i.i.i.lcssa
  %xtraiter333 = and i64 %12, 3
  %lcmp.mod334.not = icmp eq i64 %xtraiter333, 0
  br i1 %lcmp.mod334.not, label %l_tail_body.i.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.i.prol

l_tail_body.i.i.i.i.prol:                         ; preds = %l_tail_body.i.i.i.i.preheader, %l_tail_body.i.i.i.i.prol
  %tacc.i.i.i570.i.prol = phi i64 [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ], [ %acc_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ]
  %ti.i.i.i569.i.prol = phi i64 [ %ti_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ], [ %idx_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ]
  %prol.iter = phi i64 [ %prol.iter.next, %l_tail_body.i.i.i.i.prol ], [ 0, %l_tail_body.i.i.i.i.preheader ]
  %tp.i.i.i.i.prol = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %ti.i.i.i569.i.prol
  %tb.i.i.i.i.prol = load i8, ptr %tp.i.i.i.i.prol, align 1
  %tz.i.i.i.i.prol = zext i8 %tb.i.i.i.i.prol to i64
  %tx.i.i.i.i.prol = xor i64 %tacc.i.i.i570.i.prol, %tz.i.i.i.i.prol
  %tacc_next.i.i.i.i.prol = mul i64 %tx.i.i.i.i.prol, 1099511628211
  %ti_next.i.i.i.i.prol = add nuw nsw i64 %ti.i.i.i569.i.prol, 1
  %prol.iter.next = add i64 %prol.iter, 1
  %prol.iter.cmp.not = icmp eq i64 %prol.iter.next, %xtraiter333
  br i1 %prol.iter.cmp.not, label %l_tail_body.i.i.i.i.prol.loopexit, label %l_tail_body.i.i.i.i.prol, !llvm.loop !51

l_tail_body.i.i.i.i.prol.loopexit:                ; preds = %l_tail_body.i.i.i.i.prol, %l_tail_body.i.i.i.i.preheader
  %tacc_next.i.i.i.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.i.i.i.preheader ], [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %tacc.i.i.i570.i.unr = phi i64 [ %acc_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ], [ %tacc_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %ti.i.i.i569.i.unr = phi i64 [ %idx_next.i.i.i.i.lcssa, %l_tail_body.i.i.i.i.preheader ], [ %ti_next.i.i.i.i.prol, %l_tail_body.i.i.i.i.prol ]
  %13 = sub i64 %idx_next.i.i.i.i.lcssa, %len.i.i.i.i
  %14 = icmp ugt i64 %13, -4
  br i1 %14, label %l_done.i.i.i.i, label %l_tail_body.i.i.i.i.preheader.new

l_tail_body.i.i.i.i.preheader.new:                ; preds = %l_tail_body.i.i.i.i.prol.loopexit
  %invariant.gep = getelementptr i8, ptr %ptr.i.i.i.i, i64 1
  %invariant.gep356 = getelementptr i8, ptr %ptr.i.i.i.i, i64 2
  %invariant.gep358 = getelementptr i8, ptr %ptr.i.i.i.i, i64 3
  br label %l_tail_body.i.i.i.i

l_body.i.i.i.i:                                   ; preds = %l_body.i.i.i.i, %l_body.i.i.i.preheader.i.new
  %acc.i.i.i566.i = phi i64 [ %seed.i.i.i.i, %l_body.i.i.i.preheader.i.new ], [ %acc_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %idx.i.i.i565.i = phi i64 [ 0, %l_body.i.i.i.preheader.i.new ], [ %idx_next.i.i.i.i.1, %l_body.i.i.i.i ]
  %niter = phi i64 [ 0, %l_body.i.i.i.preheader.i.new ], [ %niter.next.1, %l_body.i.i.i.i ]
  %lp.i.i.i.i = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %idx.i.i.i565.i
  %lane.i.i.i.i = load i64, ptr %lp.i.i.i.i, align 4
  %lm.i.i.i.i = mul i64 %lane.i.i.i.i, -4417276706812531889
  %lx.i.i.i.i = xor i64 %lm.i.i.i.i, %acc.i.i.i566.i
  %s1.i2.i.i.i.i = lshr i64 %lx.i.i.i.i, 30
  %x1.i3.i.i.i.i = xor i64 %s1.i2.i.i.i.i, %lx.i.i.i.i
  %m1.i4.i.i.i.i = mul i64 %x1.i3.i.i.i.i, -4658895280553007687
  %s2.i5.i.i.i.i = lshr i64 %m1.i4.i.i.i.i, 27
  %x2.i6.i.i.i.i = xor i64 %s2.i5.i.i.i.i, %m1.i4.i.i.i.i
  %m2.i7.i.i.i.i = mul i64 %x2.i6.i.i.i.i, -7723592293110705685
  %s3.i8.i.i.i.i = lshr i64 %m2.i7.i.i.i.i, 31
  %x3.i9.i.i.i.i = xor i64 %s3.i8.i.i.i.i, %m2.i7.i.i.i.i
  %acc_next.i.i.i.i = add i64 %x3.i9.i.i.i.i, %idx.i.i.i565.i
  %idx_next.i.i.i.i = or disjoint i64 %idx.i.i.i565.i, 8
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
  %idx_next.i.i.i.i.1 = add nuw nsw i64 %idx.i.i.i565.i, 16
  %niter.next.1 = add i64 %niter, 2
  %niter.ncmp.1.not = icmp eq i64 %niter.next.1, %unroll_iter
  br i1 %niter.ncmp.1.not, label %l_tail_cond.i.i.i.preheader.i.unr-lcssa, label %l_body.i.i.i.i

l_tail_body.i.i.i.i:                              ; preds = %l_tail_body.i.i.i.i, %l_tail_body.i.i.i.i.preheader.new
  %tacc.i.i.i570.i = phi i64 [ %tacc.i.i.i570.i.unr, %l_tail_body.i.i.i.i.preheader.new ], [ %tacc_next.i.i.i.i.3, %l_tail_body.i.i.i.i ]
  %ti.i.i.i569.i = phi i64 [ %ti.i.i.i569.i.unr, %l_tail_body.i.i.i.i.preheader.new ], [ %ti_next.i.i.i.i.3, %l_tail_body.i.i.i.i ]
  %tp.i.i.i.i = getelementptr inbounds i8, ptr %ptr.i.i.i.i, i64 %ti.i.i.i569.i
  %tb.i.i.i.i = load i8, ptr %tp.i.i.i.i, align 1
  %tz.i.i.i.i = zext i8 %tb.i.i.i.i to i64
  %tx.i.i.i.i = xor i64 %tacc.i.i.i570.i, %tz.i.i.i.i
  %tacc_next.i.i.i.i = mul i64 %tx.i.i.i.i, 1099511628211
  %gep = getelementptr i8, ptr %invariant.gep, i64 %ti.i.i.i569.i
  %tb.i.i.i.i.1 = load i8, ptr %gep, align 1
  %tz.i.i.i.i.1 = zext i8 %tb.i.i.i.i.1 to i64
  %tx.i.i.i.i.1 = xor i64 %tacc_next.i.i.i.i, %tz.i.i.i.i.1
  %tacc_next.i.i.i.i.1 = mul i64 %tx.i.i.i.i.1, 1099511628211
  %gep357 = getelementptr i8, ptr %invariant.gep356, i64 %ti.i.i.i569.i
  %tb.i.i.i.i.2 = load i8, ptr %gep357, align 1
  %tz.i.i.i.i.2 = zext i8 %tb.i.i.i.i.2 to i64
  %tx.i.i.i.i.2 = xor i64 %tacc_next.i.i.i.i.1, %tz.i.i.i.i.2
  %tacc_next.i.i.i.i.2 = mul i64 %tx.i.i.i.i.2, 1099511628211
  %gep359 = getelementptr i8, ptr %invariant.gep358, i64 %ti.i.i.i569.i
  %tb.i.i.i.i.3 = load i8, ptr %gep359, align 1
  %tz.i.i.i.i.3 = zext i8 %tb.i.i.i.i.3 to i64
  %tx.i.i.i.i.3 = xor i64 %tacc_next.i.i.i.i.2, %tz.i.i.i.i.3
  %tacc_next.i.i.i.i.3 = mul i64 %tx.i.i.i.i.3, 1099511628211
  %ti_next.i.i.i.i.3 = add nuw nsw i64 %ti.i.i.i569.i, 4
  %exitcond629.not.i.3 = icmp eq i64 %ti_next.i.i.i.i.3, %len.i.i.i.i
  br i1 %exitcond629.not.i.3, label %l_done.i.i.i.i, label %l_tail_body.i.i.i.i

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
  br i1 %is_z.i.i.i.i, label %archx_dict_lookup_str.exit.i, label %chk_ctrl.i.i.i.i

chk_ctrl.i.i.i.i:                                 ; preds = %archx_hash_str.exit.i.i.i
  %ctrl.i.i.i.i = load ptr, ptr %ctrl_p.i.i.i.i, align 8
  %c_null.i.i.i.i = icmp eq ptr %ctrl.i.i.i.i, null
  br i1 %c_null.i.i.i.i, label %archx_dict_lookup_str.exit.i, label %do_probe.i.i.i.i

do_probe.i.i.i.i:                                 ; preds = %chk_ctrl.i.i.i.i
  %mask.i.i.i.i = load i64, ptr %mask_p.i.i.i.i, align 8
  %keys.i.i.i.i = load ptr, ptr %keys_p.i.i.i.i, align 8
  %15 = getelementptr i8, ptr %ctrl.i.i.i.i, i64 %mask.i.i.i.i
  %idx_base.i.i.i.i = getelementptr i8, ptr %15, i64 17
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
  %has_m.not.i.i.i572.i = icmp eq i16 %mbits.i.i.i.i, 0
  br i1 %has_m.not.i.i.i572.i, label %chk_empty.i.i.i.i, label %chk_key.i.i.i.preheader.i

chk_key.i.i.i.preheader.i:                        ; preds = %probe.i.i.i.i
  %mmask0.i.i.i.i = zext i16 %mbits.i.i.i.i to i32
  br label %chk_key.i.i.i.i

chk_key.i.i.i.i:                                  ; preds = %mbit_cont.i.i.i.i, %chk_key.i.i.i.preheader.i
  %mmask.i.i.i573.i = phi i32 [ %mmask_next.i.i.i.i, %mbit_cont.i.i.i.i ], [ %mmask0.i.i.i.i, %chk_key.i.i.i.preheader.i ]
  %tz.i2.i.i.i = call i32 @llvm.cttz.i32(i32 %mmask.i.i.i573.i, i1 true), !range !53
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
  %mm1.i.i.i.i = add nsw i32 %mmask.i.i.i573.i, -1
  %mmask_next.i.i.i.i = and i32 %mm1.i.i.i.i, %mmask.i.i.i573.i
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
  %16 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i.i, i1 true), !range !54
  %atz64.i.i.i.i = zext nneg i16 %16 to i64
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
  %t92.i = icmp sgt i64 %didx.i.i, -1
  br i1 %t92.i, label %dupd.ok.25.i, label %dupd.miss.26.i

dupd.miss.26.i:                                   ; preds = %archx_dict_lookup_str.exit.i
  call fastcc void @archx_key_fail()
  unreachable

dupd.ok.25.i:                                     ; preds = %archx_dict_lookup_str.exit.i
  %t96.i = load ptr, ptr %t26.i, align 8
  %t97.i = getelementptr inbounds i64, ptr %t96.i, i64 %didx.i.i
  %t98.i = load i64, ptr %t97.i, align 8
  %t105.i = urem i64 %for.step.53.0574.i, 7
  %t113.i = add nuw nsw i64 %t105.i, 1
  %t116.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t98.i, i64 %t113.i)
  %t118.i = extractvalue { i64, i1 } %t116.i, 1
  br i1 %t118.i, label %overflow.add.31.i, label %overflow.ok.32.i

overflow.add.31.i:                                ; preds = %dupd.ok.25.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.32.i:                                 ; preds = %dupd.ok.25.i
  %t117.i = extractvalue { i64, i1 } %t116.i, 0
  store i64 %t117.i, ptr %t97.i, align 8
  %tag.i.i = and i64 %w1.i.i.i.i, 1
  %owned.not.i.i = icmp eq i64 %tag.i.i, 0
  %or.cond528.i = select i1 %short.i.i.i.i, i1 true, i1 %owned.not.i.i
  br i1 %or.cond528.i, label %archx_str_drop.exit.i, label %do_free.i.i

do_free.i.i:                                      ; preds = %overflow.ok.32.i
  %raw.i.i = and i64 %w1.i.i.i.i, -2
  %ptr.i.i = inttoptr i64 %raw.i.i to ptr
  call void @free(ptr %ptr.i.i)
  br label %archx_str_drop.exit.i

archx_str_drop.exit.i:                            ; preds = %do_free.i.i, %overflow.ok.32.i
  %t121.i = add nuw nsw i64 %for.step.53.0574.i, 1
  %exitcond630.not.i = icmp eq i64 %t121.i, 8192
  br i1 %exitcond630.not.i, label %for.cond.33.preheader.i, label %nidx.ok.24.i

nidx.ok.44.i:                                     ; preds = %for.cond.33.preheader.i, %archx_str_drop.exit47.i
  %var.str_checksum.0.1587.i = phi i64 [ %var.str_checksum.0.0609.i, %for.cond.33.preheader.i ], [ %t171.i, %archx_str_drop.exit47.i ]
  %for.p.122.0586.i = phi i64 [ 0, %for.cond.33.preheader.i ], [ %t175.i, %archx_str_drop.exit47.i ]
  %t127.i = mul nuw nsw i64 %for.p.122.0586.i, 131
  %t132.i = add nuw nsw i64 %t127.i, %t129.i
  %t140.i = and i64 %t132.i, 1023
  %t154.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.3, i64 %t140.i
  %t155.unpack.i = load i64, ptr %t154.i, align 8
  %17 = insertvalue %ArchxStr poison, i64 %t155.unpack.i, 0
  %t155.elt28.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.3, i64 %t140.i, i32 1
  %t155.unpack29.i = load i64, ptr %t155.elt28.i, align 8
  %t15530.i = insertvalue %ArchxStr %17, i64 %t155.unpack29.i, 1
  %len.i495.i = and i64 %t155.unpack.i, 4294967295
  %long.i496.i = icmp ult i64 %len.i495.i, 13
  %tag.i499.i = and i64 %t155.unpack29.i, 3
  %owned.not.i500.i = icmp eq i64 %tag.i499.i, 0
  %or.cond529.i = select i1 %long.i496.i, i1 true, i1 %owned.not.i500.i
  br i1 %or.cond529.i, label %archx_str_clone.exit511.i, label %dup_heap.i501.i

dup_heap.i501.i:                                  ; preds = %nidx.ok.44.i
  %dst.i502.i = call noalias align 16 ptr @malloc(i64 %len.i495.i)
  %isnull.i503.i = icmp eq ptr %dst.i502.i, null
  br i1 %isnull.i503.i, label %oom.i510.i, label %copy.i504.i

oom.i510.i:                                       ; preds = %dup_heap.i501.i
  call fastcc void @archx_oom_fail()
  unreachable

copy.i504.i:                                      ; preds = %dup_heap.i501.i
  %src_i.i505.i = and i64 %t155.unpack29.i, -4
  %src.i506.i = inttoptr i64 %src_i.i505.i to ptr
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i502.i, ptr nonnull align 4 %src.i506.i, i64 %len.i495.i, i1 false)
  %dst_i.i507.i = ptrtoint ptr %dst.i502.i to i64
  %tagged.i508.i = or disjoint i64 %dst_i.i507.i, 1
  %out.i509.i = insertvalue %ArchxStr %t15530.i, i64 %tagged.i508.i, 1
  br label %archx_str_clone.exit511.i

archx_str_clone.exit511.i:                        ; preds = %copy.i504.i, %nidx.ok.44.i
  %common.ret.op.i497.i = phi %ArchxStr [ %out.i509.i, %copy.i504.i ], [ %t15530.i, %nidx.ok.44.i ]
  %w0.i.i.i48.i = extractvalue %ArchxStr %common.ret.op.i497.i, 0
  %w1.i.i.i49.i = extractvalue %ArchxStr %common.ret.op.i497.i, 1
  %len.i.i.i50.i = and i64 %w0.i.i.i48.i, 4294967295
  %short.i.i.i51.i = icmp ult i64 %len.i.i.i50.i, 13
  br i1 %short.i.i.i51.i, label %sso_hash.i.i.i192.i, label %l_body.i.i.i177.preheader.i

sso_hash.i.i.i192.i:                              ; preds = %archx_str_clone.exit511.i
  %p0_raw.i.i.i193.i = lshr i64 %w0.i.i.i48.i, 32
  %le4.i.i.i194.i = icmp ult i64 %len.i.i.i50.i, 5
  br i1 %le4.i.i.i194.i, label %sso_le4.i.i.i218.i, label %sso_gt4.i.i.i195.i

sso_le4.i.i.i218.i:                               ; preds = %sso_hash.i.i.i192.i
  %sh0.i.i.i219.i = shl nuw nsw i64 %len.i.i.i50.i, 3
  %notmask1.i.i.i220.i = shl nsw i64 -1, %sh0.i.i.i219.i
  %m0.i.i.i221.i = xor i64 %notmask1.i.i.i220.i, -1
  %p0_4.i.i.i222.i = and i64 %p0_raw.i.i.i193.i, %m0.i.i.i221.i
  br label %sso_mix.i.i.i203.i

sso_gt4.i.i.i195.i:                               ; preds = %sso_hash.i.i.i192.i
  %eq12.i.i.i196.i = icmp eq i64 %len.i.i.i50.i, 12
  br i1 %eq12.i.i.i196.i, label %sso_mix.i.i.i203.i, label %sso_mid.i.i.i197.i

sso_mid.i.i.i197.i:                               ; preds = %sso_gt4.i.i.i195.i
  %rem.i.i.i198.i = shl nuw nsw i64 %len.i.i.i50.i, 3
  %sh1.i.i.i199.i = add nsw i64 %rem.i.i.i198.i, -32
  %notmask.i.i.i200.i = shl nsw i64 -1, %sh1.i.i.i199.i
  %m1.i.i.i201.i = xor i64 %notmask.i.i.i200.i, -1
  %p1_m.i.i.i202.i = and i64 %w1.i.i.i49.i, %m1.i.i.i201.i
  br label %sso_mix.i.i.i203.i

sso_mix.i.i.i203.i:                               ; preds = %sso_mid.i.i.i197.i, %sso_gt4.i.i.i195.i, %sso_le4.i.i.i218.i
  %p0.i.i.i204.i = phi i64 [ %p0_4.i.i.i222.i, %sso_le4.i.i.i218.i ], [ %p0_raw.i.i.i193.i, %sso_mid.i.i.i197.i ], [ %p0_raw.i.i.i193.i, %sso_gt4.i.i.i195.i ]
  %p1.i.i.i205.i = phi i64 [ 0, %sso_le4.i.i.i218.i ], [ %p1_m.i.i.i202.i, %sso_mid.i.i.i197.i ], [ %w1.i.i.i49.i, %sso_gt4.i.i.i195.i ]
  %a0.i.i.i206.i = mul i64 %p0.i.i.i204.i, -7046029254386353131
  %a1.i.i.i207.i = mul i64 %p1.i.i.i205.i, -4417276706812531889
  %ax.i.i.i208.i = xor i64 %a1.i.i.i207.i, %a0.i.i.i206.i
  %s1.i10.i.i.i210.i = lshr i64 %ax.i.i.i208.i, 30
  %18 = xor i64 %len.i.i.i50.i, %s1.i10.i.i.i210.i
  %x1.i11.i.i.i211.i = xor i64 %18, %ax.i.i.i208.i
  br label %archx_hash_str.exit.i.i74.i

l_body.i.i.i177.preheader.i:                      ; preds = %archx_str_clone.exit511.i
  %raw.i.i.i53.i = and i64 %w1.i.i.i49.i, -4
  %ptr.i.i.i54.i = inttoptr i64 %raw.i.i.i53.i to ptr
  %seed.i.i.i55.i = mul i64 %len.i.i.i50.i, -7046029254386353131
  %19 = add nsw i64 %len.i.i.i50.i, -8
  %20 = icmp ult i64 %19, 8
  br i1 %20, label %l_tail_cond.i.i.i61.preheader.i.unr-lcssa, label %l_body.i.i.i177.preheader.i.new

l_body.i.i.i177.preheader.i.new:                  ; preds = %l_body.i.i.i177.preheader.i
  %21 = lshr i64 %19, 3
  %22 = add nuw nsw i64 %21, 1
  %unroll_iter339 = and i64 %22, 4611686018427387902
  br label %l_body.i.i.i177.i

l_tail_cond.i.i.i61.preheader.i.unr-lcssa:        ; preds = %l_body.i.i.i177.i, %l_body.i.i.i177.preheader.i
  %acc_next.i.i.i190.i.lcssa.ph = phi i64 [ undef, %l_body.i.i.i177.preheader.i ], [ %acc_next.i.i.i190.i.1, %l_body.i.i.i177.i ]
  %idx_next.i.i.i191.i.lcssa.ph = phi i64 [ undef, %l_body.i.i.i177.preheader.i ], [ %idx_next.i.i.i191.i.1, %l_body.i.i.i177.i ]
  %acc.i.i.i58577.i.unr = phi i64 [ %seed.i.i.i55.i, %l_body.i.i.i177.preheader.i ], [ %acc_next.i.i.i190.i.1, %l_body.i.i.i177.i ]
  %idx.i.i.i57576.i.unr = phi i64 [ 0, %l_body.i.i.i177.preheader.i ], [ %idx_next.i.i.i191.i.1, %l_body.i.i.i177.i ]
  %23 = and i64 %19, 8
  %lcmp.mod336.not.not = icmp eq i64 %23, 0
  br i1 %lcmp.mod336.not.not, label %l_body.i.i.i177.i.epil, label %l_tail_cond.i.i.i61.preheader.i

l_body.i.i.i177.i.epil:                           ; preds = %l_tail_cond.i.i.i61.preheader.i.unr-lcssa
  %lp.i.i.i178.i.epil = getelementptr inbounds i8, ptr %ptr.i.i.i54.i, i64 %idx.i.i.i57576.i.unr
  %lane.i.i.i179.i.epil = load i64, ptr %lp.i.i.i178.i.epil, align 4
  %lm.i.i.i180.i.epil = mul i64 %lane.i.i.i179.i.epil, -4417276706812531889
  %lx.i.i.i181.i.epil = xor i64 %lm.i.i.i180.i.epil, %acc.i.i.i58577.i.unr
  %s1.i2.i.i.i182.i.epil = lshr i64 %lx.i.i.i181.i.epil, 30
  %x1.i3.i.i.i183.i.epil = xor i64 %s1.i2.i.i.i182.i.epil, %lx.i.i.i181.i.epil
  %m1.i4.i.i.i184.i.epil = mul i64 %x1.i3.i.i.i183.i.epil, -4658895280553007687
  %s2.i5.i.i.i185.i.epil = lshr i64 %m1.i4.i.i.i184.i.epil, 27
  %x2.i6.i.i.i186.i.epil = xor i64 %s2.i5.i.i.i185.i.epil, %m1.i4.i.i.i184.i.epil
  %m2.i7.i.i.i187.i.epil = mul i64 %x2.i6.i.i.i186.i.epil, -7723592293110705685
  %s3.i8.i.i.i188.i.epil = lshr i64 %m2.i7.i.i.i187.i.epil, 31
  %x3.i9.i.i.i189.i.epil = xor i64 %s3.i8.i.i.i188.i.epil, %m2.i7.i.i.i187.i.epil
  %acc_next.i.i.i190.i.epil = add i64 %x3.i9.i.i.i189.i.epil, %idx.i.i.i57576.i.unr
  %idx_next.i.i.i191.i.epil = add nuw nsw i64 %idx.i.i.i57576.i.unr, 8
  br label %l_tail_cond.i.i.i61.preheader.i

l_tail_cond.i.i.i61.preheader.i:                  ; preds = %l_tail_cond.i.i.i61.preheader.i.unr-lcssa, %l_body.i.i.i177.i.epil
  %acc_next.i.i.i190.i.lcssa = phi i64 [ %acc_next.i.i.i190.i.lcssa.ph, %l_tail_cond.i.i.i61.preheader.i.unr-lcssa ], [ %acc_next.i.i.i190.i.epil, %l_body.i.i.i177.i.epil ]
  %idx_next.i.i.i191.i.lcssa = phi i64 [ %idx_next.i.i.i191.i.lcssa.ph, %l_tail_cond.i.i.i61.preheader.i.unr-lcssa ], [ %idx_next.i.i.i191.i.epil, %l_body.i.i.i177.i.epil ]
  %tmore.i.i.i64580.i = icmp ult i64 %idx_next.i.i.i191.i.lcssa, %len.i.i.i50.i
  br i1 %tmore.i.i.i64580.i, label %l_tail_body.i.i.i170.i.preheader, label %l_done.i.i.i65.i

l_tail_body.i.i.i170.i.preheader:                 ; preds = %l_tail_cond.i.i.i61.preheader.i
  %24 = sub i64 %w0.i.i.i48.i, %idx_next.i.i.i191.i.lcssa
  %xtraiter341 = and i64 %24, 3
  %lcmp.mod342.not = icmp eq i64 %xtraiter341, 0
  br i1 %lcmp.mod342.not, label %l_tail_body.i.i.i170.i.prol.loopexit, label %l_tail_body.i.i.i170.i.prol

l_tail_body.i.i.i170.i.prol:                      ; preds = %l_tail_body.i.i.i170.i.preheader, %l_tail_body.i.i.i170.i.prol
  %tacc.i.i.i63582.i.prol = phi i64 [ %tacc_next.i.i.i175.i.prol, %l_tail_body.i.i.i170.i.prol ], [ %acc_next.i.i.i190.i.lcssa, %l_tail_body.i.i.i170.i.preheader ]
  %ti.i.i.i62581.i.prol = phi i64 [ %ti_next.i.i.i176.i.prol, %l_tail_body.i.i.i170.i.prol ], [ %idx_next.i.i.i191.i.lcssa, %l_tail_body.i.i.i170.i.preheader ]
  %prol.iter343 = phi i64 [ %prol.iter343.next, %l_tail_body.i.i.i170.i.prol ], [ 0, %l_tail_body.i.i.i170.i.preheader ]
  %tp.i.i.i171.i.prol = getelementptr inbounds i8, ptr %ptr.i.i.i54.i, i64 %ti.i.i.i62581.i.prol
  %tb.i.i.i172.i.prol = load i8, ptr %tp.i.i.i171.i.prol, align 1
  %tz.i.i.i173.i.prol = zext i8 %tb.i.i.i172.i.prol to i64
  %tx.i.i.i174.i.prol = xor i64 %tacc.i.i.i63582.i.prol, %tz.i.i.i173.i.prol
  %tacc_next.i.i.i175.i.prol = mul i64 %tx.i.i.i174.i.prol, 1099511628211
  %ti_next.i.i.i176.i.prol = add nuw nsw i64 %ti.i.i.i62581.i.prol, 1
  %prol.iter343.next = add i64 %prol.iter343, 1
  %prol.iter343.cmp.not = icmp eq i64 %prol.iter343.next, %xtraiter341
  br i1 %prol.iter343.cmp.not, label %l_tail_body.i.i.i170.i.prol.loopexit, label %l_tail_body.i.i.i170.i.prol, !llvm.loop !55

l_tail_body.i.i.i170.i.prol.loopexit:             ; preds = %l_tail_body.i.i.i170.i.prol, %l_tail_body.i.i.i170.i.preheader
  %tacc_next.i.i.i175.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.i.i170.i.preheader ], [ %tacc_next.i.i.i175.i.prol, %l_tail_body.i.i.i170.i.prol ]
  %tacc.i.i.i63582.i.unr = phi i64 [ %acc_next.i.i.i190.i.lcssa, %l_tail_body.i.i.i170.i.preheader ], [ %tacc_next.i.i.i175.i.prol, %l_tail_body.i.i.i170.i.prol ]
  %ti.i.i.i62581.i.unr = phi i64 [ %idx_next.i.i.i191.i.lcssa, %l_tail_body.i.i.i170.i.preheader ], [ %ti_next.i.i.i176.i.prol, %l_tail_body.i.i.i170.i.prol ]
  %25 = sub i64 %idx_next.i.i.i191.i.lcssa, %len.i.i.i50.i
  %26 = icmp ugt i64 %25, -4
  br i1 %26, label %l_done.i.i.i65.i, label %l_tail_body.i.i.i170.i.preheader.new

l_tail_body.i.i.i170.i.preheader.new:             ; preds = %l_tail_body.i.i.i170.i.prol.loopexit
  %invariant.gep360 = getelementptr i8, ptr %ptr.i.i.i54.i, i64 1
  %invariant.gep362 = getelementptr i8, ptr %ptr.i.i.i54.i, i64 2
  %invariant.gep364 = getelementptr i8, ptr %ptr.i.i.i54.i, i64 3
  br label %l_tail_body.i.i.i170.i

l_body.i.i.i177.i:                                ; preds = %l_body.i.i.i177.i, %l_body.i.i.i177.preheader.i.new
  %acc.i.i.i58577.i = phi i64 [ %seed.i.i.i55.i, %l_body.i.i.i177.preheader.i.new ], [ %acc_next.i.i.i190.i.1, %l_body.i.i.i177.i ]
  %idx.i.i.i57576.i = phi i64 [ 0, %l_body.i.i.i177.preheader.i.new ], [ %idx_next.i.i.i191.i.1, %l_body.i.i.i177.i ]
  %niter340 = phi i64 [ 0, %l_body.i.i.i177.preheader.i.new ], [ %niter340.next.1, %l_body.i.i.i177.i ]
  %lp.i.i.i178.i = getelementptr inbounds i8, ptr %ptr.i.i.i54.i, i64 %idx.i.i.i57576.i
  %lane.i.i.i179.i = load i64, ptr %lp.i.i.i178.i, align 4
  %lm.i.i.i180.i = mul i64 %lane.i.i.i179.i, -4417276706812531889
  %lx.i.i.i181.i = xor i64 %lm.i.i.i180.i, %acc.i.i.i58577.i
  %s1.i2.i.i.i182.i = lshr i64 %lx.i.i.i181.i, 30
  %x1.i3.i.i.i183.i = xor i64 %s1.i2.i.i.i182.i, %lx.i.i.i181.i
  %m1.i4.i.i.i184.i = mul i64 %x1.i3.i.i.i183.i, -4658895280553007687
  %s2.i5.i.i.i185.i = lshr i64 %m1.i4.i.i.i184.i, 27
  %x2.i6.i.i.i186.i = xor i64 %s2.i5.i.i.i185.i, %m1.i4.i.i.i184.i
  %m2.i7.i.i.i187.i = mul i64 %x2.i6.i.i.i186.i, -7723592293110705685
  %s3.i8.i.i.i188.i = lshr i64 %m2.i7.i.i.i187.i, 31
  %x3.i9.i.i.i189.i = xor i64 %s3.i8.i.i.i188.i, %m2.i7.i.i.i187.i
  %acc_next.i.i.i190.i = add i64 %x3.i9.i.i.i189.i, %idx.i.i.i57576.i
  %idx_next.i.i.i191.i = or disjoint i64 %idx.i.i.i57576.i, 8
  %lp.i.i.i178.i.1 = getelementptr inbounds i8, ptr %ptr.i.i.i54.i, i64 %idx_next.i.i.i191.i
  %lane.i.i.i179.i.1 = load i64, ptr %lp.i.i.i178.i.1, align 4
  %lm.i.i.i180.i.1 = mul i64 %lane.i.i.i179.i.1, -4417276706812531889
  %lx.i.i.i181.i.1 = xor i64 %lm.i.i.i180.i.1, %acc_next.i.i.i190.i
  %s1.i2.i.i.i182.i.1 = lshr i64 %lx.i.i.i181.i.1, 30
  %x1.i3.i.i.i183.i.1 = xor i64 %s1.i2.i.i.i182.i.1, %lx.i.i.i181.i.1
  %m1.i4.i.i.i184.i.1 = mul i64 %x1.i3.i.i.i183.i.1, -4658895280553007687
  %s2.i5.i.i.i185.i.1 = lshr i64 %m1.i4.i.i.i184.i.1, 27
  %x2.i6.i.i.i186.i.1 = xor i64 %s2.i5.i.i.i185.i.1, %m1.i4.i.i.i184.i.1
  %m2.i7.i.i.i187.i.1 = mul i64 %x2.i6.i.i.i186.i.1, -7723592293110705685
  %s3.i8.i.i.i188.i.1 = lshr i64 %m2.i7.i.i.i187.i.1, 31
  %x3.i9.i.i.i189.i.1 = xor i64 %s3.i8.i.i.i188.i.1, %m2.i7.i.i.i187.i.1
  %acc_next.i.i.i190.i.1 = add i64 %x3.i9.i.i.i189.i.1, %idx_next.i.i.i191.i
  %idx_next.i.i.i191.i.1 = add nuw nsw i64 %idx.i.i.i57576.i, 16
  %niter340.next.1 = add i64 %niter340, 2
  %niter340.ncmp.1.not = icmp eq i64 %niter340.next.1, %unroll_iter339
  br i1 %niter340.ncmp.1.not, label %l_tail_cond.i.i.i61.preheader.i.unr-lcssa, label %l_body.i.i.i177.i

l_tail_body.i.i.i170.i:                           ; preds = %l_tail_body.i.i.i170.i, %l_tail_body.i.i.i170.i.preheader.new
  %tacc.i.i.i63582.i = phi i64 [ %tacc.i.i.i63582.i.unr, %l_tail_body.i.i.i170.i.preheader.new ], [ %tacc_next.i.i.i175.i.3, %l_tail_body.i.i.i170.i ]
  %ti.i.i.i62581.i = phi i64 [ %ti.i.i.i62581.i.unr, %l_tail_body.i.i.i170.i.preheader.new ], [ %ti_next.i.i.i176.i.3, %l_tail_body.i.i.i170.i ]
  %tp.i.i.i171.i = getelementptr inbounds i8, ptr %ptr.i.i.i54.i, i64 %ti.i.i.i62581.i
  %tb.i.i.i172.i = load i8, ptr %tp.i.i.i171.i, align 1
  %tz.i.i.i173.i = zext i8 %tb.i.i.i172.i to i64
  %tx.i.i.i174.i = xor i64 %tacc.i.i.i63582.i, %tz.i.i.i173.i
  %tacc_next.i.i.i175.i = mul i64 %tx.i.i.i174.i, 1099511628211
  %gep361 = getelementptr i8, ptr %invariant.gep360, i64 %ti.i.i.i62581.i
  %tb.i.i.i172.i.1 = load i8, ptr %gep361, align 1
  %tz.i.i.i173.i.1 = zext i8 %tb.i.i.i172.i.1 to i64
  %tx.i.i.i174.i.1 = xor i64 %tacc_next.i.i.i175.i, %tz.i.i.i173.i.1
  %tacc_next.i.i.i175.i.1 = mul i64 %tx.i.i.i174.i.1, 1099511628211
  %gep363 = getelementptr i8, ptr %invariant.gep362, i64 %ti.i.i.i62581.i
  %tb.i.i.i172.i.2 = load i8, ptr %gep363, align 1
  %tz.i.i.i173.i.2 = zext i8 %tb.i.i.i172.i.2 to i64
  %tx.i.i.i174.i.2 = xor i64 %tacc_next.i.i.i175.i.1, %tz.i.i.i173.i.2
  %tacc_next.i.i.i175.i.2 = mul i64 %tx.i.i.i174.i.2, 1099511628211
  %gep365 = getelementptr i8, ptr %invariant.gep364, i64 %ti.i.i.i62581.i
  %tb.i.i.i172.i.3 = load i8, ptr %gep365, align 1
  %tz.i.i.i173.i.3 = zext i8 %tb.i.i.i172.i.3 to i64
  %tx.i.i.i174.i.3 = xor i64 %tacc_next.i.i.i175.i.2, %tz.i.i.i173.i.3
  %tacc_next.i.i.i175.i.3 = mul i64 %tx.i.i.i174.i.3, 1099511628211
  %ti_next.i.i.i176.i.3 = add nuw nsw i64 %ti.i.i.i62581.i, 4
  %exitcond631.not.i.3 = icmp eq i64 %ti_next.i.i.i176.i.3, %len.i.i.i50.i
  br i1 %exitcond631.not.i.3, label %l_done.i.i.i65.i, label %l_tail_body.i.i.i170.i

l_done.i.i.i65.i:                                 ; preds = %l_tail_body.i.i.i170.i.prol.loopexit, %l_tail_body.i.i.i170.i, %l_tail_cond.i.i.i61.preheader.i
  %tacc.i.i.i63.lcssa.i = phi i64 [ %acc_next.i.i.i190.i.lcssa, %l_tail_cond.i.i.i61.preheader.i ], [ %tacc_next.i.i.i175.i.lcssa.unr, %l_tail_body.i.i.i170.i.prol.loopexit ], [ %tacc_next.i.i.i175.i.3, %l_tail_body.i.i.i170.i ]
  %s1.i.i.i.i66.i = lshr i64 %tacc.i.i.i63.lcssa.i, 30
  %x1.i.i.i.i67.i = xor i64 %s1.i.i.i.i66.i, %tacc.i.i.i63.lcssa.i
  br label %archx_hash_str.exit.i.i74.i

archx_hash_str.exit.i.i74.i:                      ; preds = %l_done.i.i.i65.i, %sso_mix.i.i.i203.i
  %x1.i.i.i.i67.sink.i = phi i64 [ %x1.i.i.i.i67.i, %l_done.i.i.i65.i ], [ %x1.i11.i.i.i211.i, %sso_mix.i.i.i203.i ]
  %m1.i.i.i.i68.i = mul i64 %x1.i.i.i.i67.sink.i, -4658895280553007687
  %s2.i.i.i.i69.i = lshr i64 %m1.i.i.i.i68.i, 27
  %x2.i.i.i.i70.i = xor i64 %s2.i.i.i.i69.i, %m1.i.i.i.i68.i
  %m2.i.i.i.i71.i = mul i64 %x2.i.i.i.i70.i, -7723592293110705685
  %s3.i.i.i.i72.i = lshr i64 %m2.i.i.i.i71.i, 31
  %x3.i.i.i.i73.i = xor i64 %s3.i.i.i.i72.i, %m2.i.i.i.i71.i
  br i1 %is_z.i.i.i.i, label %archx_dict_lookup_str.exit223.i, label %chk_ctrl.i.i.i78.i

chk_ctrl.i.i.i78.i:                               ; preds = %archx_hash_str.exit.i.i74.i
  %ctrl.i.i.i81.i = load ptr, ptr %ctrl_p.i.i.i.i, align 8
  %c_null.i.i.i82.i = icmp eq ptr %ctrl.i.i.i81.i, null
  br i1 %c_null.i.i.i82.i, label %archx_dict_lookup_str.exit223.i, label %do_probe.i.i.i83.i

do_probe.i.i.i83.i:                               ; preds = %chk_ctrl.i.i.i78.i
  %mask.i.i.i86.i = load i64, ptr %mask_p.i.i.i.i, align 8
  %keys.i.i.i87.i = load ptr, ptr %keys_p.i.i.i.i, align 8
  %27 = getelementptr i8, ptr %ctrl.i.i.i81.i, i64 %mask.i.i.i86.i
  %idx_base.i.i.i88.i = getelementptr i8, ptr %27, i64 17
  %h2_64.i.i.i89.i = lshr i64 %m2.i.i.i.i71.i, 57
  %h2.i.i.i90.i = trunc i64 %h2_64.i.i.i89.i to i8
  %h2_ins.i.i.i91.i = insertelement <16 x i8> poison, i8 %h2.i.i.i90.i, i64 0
  %h2_vec.i.i.i92.i = shufflevector <16 x i8> %h2_ins.i.i.i91.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0.i.i.i93.i = and i64 %mask.i.i.i86.i, %x3.i.i.i.i73.i
  %bp_i.i.i.i.i137.i = and i64 %w1.i.i.i49.i, -4
  %bp.i.i.i.i141.i = inttoptr i64 %bp_i.i.i.i.i137.i to ptr
  %bp4.i.i.i.i143.i = getelementptr inbounds i8, ptr %bp.i.i.i.i141.i, i64 4
  %rem.i.i.i.i144.i = add nsw i64 %len.i.i.i50.i, -4
  br label %probe.i.i.i94.i

probe.i.i.i94.i:                                  ; preds = %next_grp.i.i.i158.i, %do_probe.i.i.i83.i
  %pos.i.i.i95.i = phi i64 [ %pos0.i.i.i93.i, %do_probe.i.i.i83.i ], [ %pos_next.i.i.i161.i, %next_grp.i.i.i158.i ]
  %step.i.i.i96.i = phi i64 [ 0, %do_probe.i.i.i83.i ], [ %step_next.i.i.i159.i, %next_grp.i.i.i158.i ]
  %avail.i.i.i97.i = phi i64 [ -1, %do_probe.i.i.i83.i ], [ %avail_cur.i.i.i152.i, %next_grp.i.i.i158.i ]
  %gp.i.i.i98.i = getelementptr inbounds i8, ptr %ctrl.i.i.i81.i, i64 %pos.i.i.i95.i
  %grp.i.i.i99.i = load <16 x i8>, ptr %gp.i.i.i98.i, align 1
  %mcmp.i.i.i100.i = icmp eq <16 x i8> %grp.i.i.i99.i, %h2_vec.i.i.i92.i
  %mbits.i.i.i101.i = bitcast <16 x i1> %mcmp.i.i.i100.i to i16
  %has_m.not.i.i.i105584.i = icmp eq i16 %mbits.i.i.i101.i, 0
  br i1 %has_m.not.i.i.i105584.i, label %chk_empty.i.i.i149.i, label %chk_key.i.i.i106.preheader.i

chk_key.i.i.i106.preheader.i:                     ; preds = %probe.i.i.i94.i
  %mmask0.i.i.i102.i = zext i16 %mbits.i.i.i101.i to i32
  br label %chk_key.i.i.i106.i

chk_key.i.i.i106.i:                               ; preds = %mbit_cont.i.i.i123.i, %chk_key.i.i.i106.preheader.i
  %mmask.i.i.i104585.i = phi i32 [ %mmask_next.i.i.i125.i, %mbit_cont.i.i.i123.i ], [ %mmask0.i.i.i102.i, %chk_key.i.i.i106.preheader.i ]
  %tz.i2.i.i107.i = call i32 @llvm.cttz.i32(i32 %mmask.i.i.i104585.i, i1 true), !range !53
  %tz64.i.i.i108.i = zext nneg i32 %tz.i2.i.i107.i to i64
  %s_add.i.i.i109.i = add i64 %pos.i.i.i95.i, %tz64.i.i.i108.i
  %slot.i.i.i110.i = and i64 %s_add.i.i.i109.i, %mask.i.i.i86.i
  %ip.i.i.i111.i = getelementptr inbounds i32, ptr %idx_base.i.i.i88.i, i64 %slot.i.i.i110.i
  %didx32.i.i.i112.i = load i32, ptr %ip.i.i.i111.i, align 4
  %didx.i.i.i113.i = zext i32 %didx32.i.i.i112.i to i64
  %kp.i.i.i114.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i87.i, i64 %didx.i.i.i113.i
  %cand_k.unpack.i.i.i115.i = load i64, ptr %kp.i.i.i114.i, align 8
  %cand_k.elt1.i.i.i116.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i87.i, i64 %didx.i.i.i113.i, i32 1
  %cand_k.unpack2.i.i.i117.i = load i64, ptr %cand_k.elt1.i.i.i116.i, align 8
  %w0_eq.i.i.i.i120.i = icmp eq i64 %cand_k.unpack.i.i.i115.i, %w0.i.i.i48.i
  br i1 %w0_eq.i.i.i.i120.i, label %chk_len.i.i.i.i131.i, label %mbit_cont.i.i.i123.i

chk_len.i.i.i.i131.i:                             ; preds = %chk_key.i.i.i106.i
  br i1 %short.i.i.i51.i, label %cmp_short.i.i.i.i147.i, label %cmp_long.i.i.i.i135.i

cmp_short.i.i.i.i147.i:                           ; preds = %chk_len.i.i.i.i131.i
  %eq_s.i.i.i.i148.i = icmp eq i64 %cand_k.unpack2.i.i.i117.i, %w1.i.i.i49.i
  br i1 %eq_s.i.i.i.i148.i, label %found.i.i.i126.i, label %mbit_cont.i.i.i123.i

cmp_long.i.i.i.i135.i:                            ; preds = %chk_len.i.i.i.i131.i
  %ap_i.i.i.i.i136.i = and i64 %cand_k.unpack2.i.i.i117.i, -4
  %same_ptr.i.i.i.i138.i = icmp eq i64 %ap_i.i.i.i.i136.i, %bp_i.i.i.i.i137.i
  br i1 %same_ptr.i.i.i.i138.i, label %found.i.i.i126.i, label %archx_str_eq.exit.i.i.i121.i

archx_str_eq.exit.i.i.i121.i:                     ; preds = %cmp_long.i.i.i.i135.i
  %ap.i.i.i.i140.i = inttoptr i64 %ap_i.i.i.i.i136.i to ptr
  %ap4.i.i.i.i142.i = getelementptr inbounds i8, ptr %ap.i.i.i.i140.i, i64 4
  %bcmp.i.i.i.i145.i = call i32 @bcmp(ptr nonnull %ap4.i.i.i.i142.i, ptr nonnull %bp4.i.i.i.i143.i, i64 %rem.i.i.i.i144.i)
  %eq_m.i.i.i.i146.i = icmp eq i32 %bcmp.i.i.i.i145.i, 0
  br i1 %eq_m.i.i.i.i146.i, label %found.i.i.i126.i, label %mbit_cont.i.i.i123.i

mbit_cont.i.i.i123.i:                             ; preds = %archx_str_eq.exit.i.i.i121.i, %cmp_short.i.i.i.i147.i, %chk_key.i.i.i106.i
  %mm1.i.i.i124.i = add nsw i32 %mmask.i.i.i104585.i, -1
  %mmask_next.i.i.i125.i = and i32 %mm1.i.i.i124.i, %mmask.i.i.i104585.i
  %has_m.not.i.i.i105.i = icmp eq i32 %mmask_next.i.i.i125.i, 0
  br i1 %has_m.not.i.i.i105.i, label %chk_empty.i.i.i149.i, label %chk_key.i.i.i106.i

chk_empty.i.i.i149.i:                             ; preds = %mbit_cont.i.i.i123.i, %probe.i.i.i94.i
  %need_a.i.i.i150.i = icmp slt i64 %avail.i.i.i97.i, 0
  br i1 %need_a.i.i.i150.i, label %find_a.i.i.i162.i, label %after_a.i.i.i151.i

find_a.i.i.i162.i:                                ; preds = %chk_empty.i.i.i149.i
  %acmp.i.i.i163.i = icmp slt <16 x i8> %grp.i.i.i99.i, zeroinitializer
  %abits16.i.i.i164.i = bitcast <16 x i1> %acmp.i.i.i163.i to i16
  %has_a0.not.i.i.i165.i = icmp eq i16 %abits16.i.i.i164.i, 0
  br i1 %has_a0.not.i.i.i165.i, label %after_a.i.i.i151.i, label %set_a.i.i.i166.i

set_a.i.i.i166.i:                                 ; preds = %find_a.i.i.i162.i
  %28 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i164.i, i1 true), !range !54
  %atz64.i.i.i167.i = zext nneg i16 %28 to i64
  %as_add.i.i.i168.i = add i64 %pos.i.i.i95.i, %atz64.i.i.i167.i
  %aslot.i.i.i169.i = and i64 %as_add.i.i.i168.i, %mask.i.i.i86.i
  br label %after_a.i.i.i151.i

after_a.i.i.i151.i:                               ; preds = %set_a.i.i.i166.i, %find_a.i.i.i162.i, %chk_empty.i.i.i149.i
  %avail_cur.i.i.i152.i = phi i64 [ %avail.i.i.i97.i, %chk_empty.i.i.i149.i ], [ -1, %find_a.i.i.i162.i ], [ %aslot.i.i.i169.i, %set_a.i.i.i166.i ]
  %ecmp.i.i.i153.i = icmp eq <16 x i8> %grp.i.i.i99.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i.i.i154.i = bitcast <16 x i1> %ecmp.i.i.i153.i to i16
  %has_e.not.i.i.i155.i = icmp eq i16 %ebits.i.i.i154.i, 0
  br i1 %has_e.not.i.i.i155.i, label %next_grp.i.i.i158.i, label %not_found_avail.i.i.i156.i

next_grp.i.i.i158.i:                              ; preds = %after_a.i.i.i151.i
  %step_next.i.i.i159.i = add i64 %step.i.i.i96.i, 16
  %padd.i.i.i160.i = add i64 %step_next.i.i.i159.i, %pos.i.i.i95.i
  %pos_next.i.i.i161.i = and i64 %padd.i.i.i160.i, %mask.i.i.i86.i
  br label %probe.i.i.i94.i

found.i.i.i126.i:                                 ; preds = %archx_str_eq.exit.i.i.i121.i, %cmp_long.i.i.i.i135.i, %cmp_short.i.i.i.i147.i
  %f0.i.i.i127.i = insertvalue { i64, i64 } poison, i64 %didx.i.i.i113.i, 0
  %f1.i.i.i128.i = insertvalue { i64, i64 } %f0.i.i.i127.i, i64 %slot.i.i.i110.i, 1
  br label %archx_dict_lookup_str.exit223.i

not_found_avail.i.i.i156.i:                       ; preds = %after_a.i.i.i151.i
  %nf1.i.i.i157.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i.i152.i, 1
  br label %archx_dict_lookup_str.exit223.i

archx_dict_lookup_str.exit223.i:                  ; preds = %not_found_avail.i.i.i156.i, %found.i.i.i126.i, %chk_ctrl.i.i.i78.i, %archx_hash_str.exit.i.i74.i
  %common.ret.op.i3.i.i129.i = phi { i64, i64 } [ %f1.i.i.i128.i, %found.i.i.i126.i ], [ %nf1.i.i.i157.i, %not_found_avail.i.i.i156.i ], [ { i64 -1, i64 -1 }, %chk_ctrl.i.i.i78.i ], [ { i64 -1, i64 -1 }, %archx_hash_str.exit.i.i74.i ]
  %didx.i130.i = extractvalue { i64, i64 } %common.ret.op.i3.i.i129.i, 0
  %t162.i = icmp sgt i64 %didx.i130.i, -1
  br i1 %t162.i, label %dget2.hit.45.i, label %dget2.merge.49.i

dget2.hit.45.i:                                   ; preds = %archx_dict_lookup_str.exit223.i
  %t166.i = load ptr, ptr %t26.i, align 8
  %t167.i = getelementptr inbounds i64, ptr %t166.i, i64 %didx.i130.i
  %t168.i = load i64, ptr %t167.i, align 8
  br label %dget2.merge.49.i

dget2.merge.49.i:                                 ; preds = %dget2.hit.45.i, %archx_dict_lookup_str.exit223.i
  %t169.i = phi i64 [ %t168.i, %dget2.hit.45.i ], [ 0, %archx_dict_lookup_str.exit223.i ]
  %t170.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.str_checksum.0.1587.i, i64 %t169.i)
  %t172.i = extractvalue { i64, i1 } %t170.i, 1
  br i1 %t172.i, label %overflow.add.50.i, label %overflow.ok.51.i

overflow.add.50.i:                                ; preds = %dget2.merge.49.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.51.i:                                 ; preds = %dget2.merge.49.i
  %t171.i = extractvalue { i64, i1 } %t170.i, 0
  %tag.i42.i = and i64 %w1.i.i.i49.i, 1
  %owned.not.i43.i = icmp eq i64 %tag.i42.i, 0
  %or.cond530.i = select i1 %short.i.i.i51.i, i1 true, i1 %owned.not.i43.i
  br i1 %or.cond530.i, label %archx_str_drop.exit47.i, label %do_free.i44.i

do_free.i44.i:                                    ; preds = %overflow.ok.51.i
  %raw.i45.i = and i64 %w1.i.i.i49.i, -2
  %ptr.i46.i = inttoptr i64 %raw.i45.i to ptr
  call void @free(ptr %ptr.i46.i)
  br label %archx_str_drop.exit47.i

archx_str_drop.exit47.i:                          ; preds = %do_free.i44.i, %overflow.ok.51.i
  %t175.i = add nuw nsw i64 %for.p.122.0586.i, 1
  %exitcond632.not.i = icmp eq i64 %t175.i, 2048
  br i1 %exitcond632.not.i, label %l_done.i.i.i234.i, label %nidx.ok.44.i

l_done.i.i.i234.i:                                ; preds = %archx_str_drop.exit47.i
  br i1 %is_z.i.i.i.i, label %archx_dict_lookup_str.exit489.i, label %chk_ctrl.i.i.i247.i

chk_ctrl.i.i.i247.i:                              ; preds = %l_done.i.i.i234.i
  %ctrl.i.i.i250.i = load ptr, ptr %ctrl_p.i.i.i.i, align 8
  %c_null.i.i.i251.i = icmp eq ptr %ctrl.i.i.i250.i, null
  br i1 %c_null.i.i.i251.i, label %archx_dict_lookup_str.exit489.i, label %do_probe.i.i.i252.i

do_probe.i.i.i252.i:                              ; preds = %chk_ctrl.i.i.i247.i
  %mask.i.i.i255.i = load i64, ptr %mask_p.i.i.i.i, align 8
  %keys.i.i.i256.i = load ptr, ptr %keys_p.i.i.i.i, align 8
  %29 = getelementptr i8, ptr %ctrl.i.i.i250.i, i64 %mask.i.i.i255.i
  %idx_base.i.i.i257.i = getelementptr i8, ptr %29, i64 17
  %pos0.i.i.i262.i = and i64 %mask.i.i.i255.i, 479829472233321983
  br label %probe.i.i.i263.i

probe.i.i.i263.i:                                 ; preds = %next_grp.i.i.i322.i, %do_probe.i.i.i252.i
  %pos.i.i.i264.i = phi i64 [ %pos0.i.i.i262.i, %do_probe.i.i.i252.i ], [ %pos_next.i.i.i325.i, %next_grp.i.i.i322.i ]
  %step.i.i.i265.i = phi i64 [ 0, %do_probe.i.i.i252.i ], [ %step_next.i.i.i323.i, %next_grp.i.i.i322.i ]
  %avail.i.i.i266.i = phi i64 [ -1, %do_probe.i.i.i252.i ], [ %avail_cur.i.i.i316.i, %next_grp.i.i.i322.i ]
  %gp.i.i.i267.i = getelementptr inbounds i8, ptr %ctrl.i.i.i250.i, i64 %pos.i.i.i264.i
  %grp.i.i.i268.i = load <16 x i8>, ptr %gp.i.i.i267.i, align 1
  %mcmp.i.i.i269.i = icmp eq <16 x i8> %grp.i.i.i268.i, <i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3>
  %mbits.i.i.i270.i = bitcast <16 x i1> %mcmp.i.i.i269.i to i16
  %has_m.not.i.i.i274594.i = icmp eq i16 %mbits.i.i.i270.i, 0
  br i1 %has_m.not.i.i.i274594.i, label %chk_empty.i.i.i313.i, label %chk_key.i.i.i275.preheader.i

chk_key.i.i.i275.preheader.i:                     ; preds = %probe.i.i.i263.i
  %mmask0.i.i.i271.i = zext i16 %mbits.i.i.i270.i to i32
  br label %chk_key.i.i.i275.i

chk_key.i.i.i275.i:                               ; preds = %mbit_cont.i.i.i291.i, %chk_key.i.i.i275.preheader.i
  %mmask.i.i.i273595.i = phi i32 [ %mmask_next.i.i.i293.i, %mbit_cont.i.i.i291.i ], [ %mmask0.i.i.i271.i, %chk_key.i.i.i275.preheader.i ]
  %tz.i2.i.i276.i = call i32 @llvm.cttz.i32(i32 %mmask.i.i.i273595.i, i1 true), !range !53
  %tz64.i.i.i277.i = zext nneg i32 %tz.i2.i.i276.i to i64
  %s_add.i.i.i278.i = add i64 %pos.i.i.i264.i, %tz64.i.i.i277.i
  %slot.i.i.i279.i = and i64 %s_add.i.i.i278.i, %mask.i.i.i255.i
  %ip.i.i.i280.i = getelementptr inbounds i32, ptr %idx_base.i.i.i257.i, i64 %slot.i.i.i279.i
  %didx32.i.i.i281.i = load i32, ptr %ip.i.i.i280.i, align 4
  %didx.i.i.i282.i = zext i32 %didx32.i.i.i281.i to i64
  %kp.i.i.i283.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i256.i, i64 %didx.i.i.i282.i
  %cand_k.unpack.i.i.i284.i = load i64, ptr %kp.i.i.i283.i, align 8
  %w0_eq.i.i.i.i288.i = icmp eq i64 %cand_k.unpack.i.i.i284.i, 8319108853555789841
  br i1 %w0_eq.i.i.i.i288.i, label %cmp_long.i.i.i.i302.i, label %mbit_cont.i.i.i291.i

cmp_long.i.i.i.i302.i:                            ; preds = %chk_key.i.i.i275.i
  %cand_k.elt1.i.i.i285.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i256.i, i64 %didx.i.i.i282.i, i32 1
  %cand_k.unpack2.i.i.i286.i = load i64, ptr %cand_k.elt1.i.i.i285.i, align 8
  %ap_i.i.i.i.i303.i = and i64 %cand_k.unpack2.i.i.i286.i, -4
  %same_ptr.i.i.i.i304.i = icmp eq i64 %ap_i.i.i.i.i303.i, ptrtoint (ptr @.str.0 to i64)
  br i1 %same_ptr.i.i.i.i304.i, label %if.merge.54.i, label %archx_str_eq.exit.i.i.i289.i

archx_str_eq.exit.i.i.i289.i:                     ; preds = %cmp_long.i.i.i.i302.i
  %ap.i.i.i.i306.i = inttoptr i64 %ap_i.i.i.i.i303.i to ptr
  %ap4.i.i.i.i307.i = getelementptr inbounds i8, ptr %ap.i.i.i.i306.i, i64 4
  %bcmp.i.i.i.i309.i = call i32 @bcmp(ptr noundef nonnull dereferenceable(13) %ap4.i.i.i.i307.i, ptr noundef nonnull dereferenceable(13) getelementptr inbounds ([18 x i8], ptr @.str.0, i64 0, i64 4), i64 13)
  %eq_m.i.i.i.i310.i = icmp eq i32 %bcmp.i.i.i.i309.i, 0
  br i1 %eq_m.i.i.i.i310.i, label %if.merge.54.i, label %mbit_cont.i.i.i291.i

mbit_cont.i.i.i291.i:                             ; preds = %archx_str_eq.exit.i.i.i289.i, %chk_key.i.i.i275.i
  %mm1.i.i.i292.i = add nsw i32 %mmask.i.i.i273595.i, -1
  %mmask_next.i.i.i293.i = and i32 %mm1.i.i.i292.i, %mmask.i.i.i273595.i
  %has_m.not.i.i.i274.i = icmp eq i32 %mmask_next.i.i.i293.i, 0
  br i1 %has_m.not.i.i.i274.i, label %chk_empty.i.i.i313.i, label %chk_key.i.i.i275.i

chk_empty.i.i.i313.i:                             ; preds = %mbit_cont.i.i.i291.i, %probe.i.i.i263.i
  %need_a.i.i.i314.i = icmp slt i64 %avail.i.i.i266.i, 0
  br i1 %need_a.i.i.i314.i, label %find_a.i.i.i326.i, label %after_a.i.i.i315.i

find_a.i.i.i326.i:                                ; preds = %chk_empty.i.i.i313.i
  %acmp.i.i.i327.i = icmp slt <16 x i8> %grp.i.i.i268.i, zeroinitializer
  %abits16.i.i.i328.i = bitcast <16 x i1> %acmp.i.i.i327.i to i16
  %has_a0.not.i.i.i329.i = icmp eq i16 %abits16.i.i.i328.i, 0
  br i1 %has_a0.not.i.i.i329.i, label %after_a.i.i.i315.i, label %set_a.i.i.i330.i

set_a.i.i.i330.i:                                 ; preds = %find_a.i.i.i326.i
  %30 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i328.i, i1 true), !range !54
  %atz64.i.i.i331.i = zext nneg i16 %30 to i64
  %as_add.i.i.i332.i = add i64 %pos.i.i.i264.i, %atz64.i.i.i331.i
  %aslot.i.i.i333.i = and i64 %as_add.i.i.i332.i, %mask.i.i.i255.i
  br label %after_a.i.i.i315.i

after_a.i.i.i315.i:                               ; preds = %set_a.i.i.i330.i, %find_a.i.i.i326.i, %chk_empty.i.i.i313.i
  %avail_cur.i.i.i316.i = phi i64 [ %avail.i.i.i266.i, %chk_empty.i.i.i313.i ], [ -1, %find_a.i.i.i326.i ], [ %aslot.i.i.i333.i, %set_a.i.i.i330.i ]
  %ecmp.i.i.i317.i = icmp eq <16 x i8> %grp.i.i.i268.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i.i.i318.i = bitcast <16 x i1> %ecmp.i.i.i317.i to i16
  %has_e.not.i.i.i319.i = icmp eq i16 %ebits.i.i.i318.i, 0
  br i1 %has_e.not.i.i.i319.i, label %next_grp.i.i.i322.i, label %probe.i.i.i396.i

next_grp.i.i.i322.i:                              ; preds = %after_a.i.i.i315.i
  %step_next.i.i.i323.i = add i64 %step.i.i.i265.i, 16
  %padd.i.i.i324.i = add i64 %step_next.i.i.i323.i, %pos.i.i.i264.i
  %pos_next.i.i.i325.i = and i64 %padd.i.i.i324.i, %mask.i.i.i255.i
  br label %probe.i.i.i263.i

probe.i.i.i396.i:                                 ; preds = %after_a.i.i.i315.i, %next_grp.i.i.i455.i
  %pos.i.i.i397.i = phi i64 [ %pos_next.i.i.i458.i, %next_grp.i.i.i455.i ], [ %pos0.i.i.i262.i, %after_a.i.i.i315.i ]
  %step.i.i.i398.i = phi i64 [ %step_next.i.i.i456.i, %next_grp.i.i.i455.i ], [ 0, %after_a.i.i.i315.i ]
  %avail.i.i.i399.i = phi i64 [ %avail_cur.i.i.i449.i, %next_grp.i.i.i455.i ], [ -1, %after_a.i.i.i315.i ]
  %gp.i.i.i400.i = getelementptr inbounds i8, ptr %ctrl.i.i.i250.i, i64 %pos.i.i.i397.i
  %grp.i.i.i401.i = load <16 x i8>, ptr %gp.i.i.i400.i, align 1
  %mcmp.i.i.i402.i = icmp eq <16 x i8> %grp.i.i.i401.i, <i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3, i8 3>
  %mbits.i.i.i403.i = bitcast <16 x i1> %mcmp.i.i.i402.i to i16
  %has_m.not.i.i.i407602.i = icmp eq i16 %mbits.i.i.i403.i, 0
  br i1 %has_m.not.i.i.i407602.i, label %chk_empty.i.i.i446.i, label %chk_key.i.i.i408.preheader.i

chk_key.i.i.i408.preheader.i:                     ; preds = %probe.i.i.i396.i
  %mmask0.i.i.i404.i = zext i16 %mbits.i.i.i403.i to i32
  br label %chk_key.i.i.i408.i

chk_key.i.i.i408.i:                               ; preds = %mbit_cont.i.i.i424.i, %chk_key.i.i.i408.preheader.i
  %mmask.i.i.i406603.i = phi i32 [ %mmask_next.i.i.i426.i, %mbit_cont.i.i.i424.i ], [ %mmask0.i.i.i404.i, %chk_key.i.i.i408.preheader.i ]
  %tz.i2.i.i409.i = call i32 @llvm.cttz.i32(i32 %mmask.i.i.i406603.i, i1 true), !range !53
  %tz64.i.i.i410.i = zext nneg i32 %tz.i2.i.i409.i to i64
  %s_add.i.i.i411.i = add i64 %pos.i.i.i397.i, %tz64.i.i.i410.i
  %slot.i.i.i412.i = and i64 %s_add.i.i.i411.i, %mask.i.i.i255.i
  %ip.i.i.i413.i = getelementptr inbounds i32, ptr %idx_base.i.i.i257.i, i64 %slot.i.i.i412.i
  %didx32.i.i.i414.i = load i32, ptr %ip.i.i.i413.i, align 4
  %didx.i.i.i415.i = zext i32 %didx32.i.i.i414.i to i64
  %kp.i.i.i416.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i256.i, i64 %didx.i.i.i415.i
  %cand_k.unpack.i.i.i417.i = load i64, ptr %kp.i.i.i416.i, align 8
  %w0_eq.i.i.i.i421.i = icmp eq i64 %cand_k.unpack.i.i.i417.i, 8319108853555789841
  br i1 %w0_eq.i.i.i.i421.i, label %cmp_long.i.i.i.i435.i, label %mbit_cont.i.i.i424.i

cmp_long.i.i.i.i435.i:                            ; preds = %chk_key.i.i.i408.i
  %cand_k.elt1.i.i.i418.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i.i256.i, i64 %didx.i.i.i415.i, i32 1
  %cand_k.unpack2.i.i.i419.i = load i64, ptr %cand_k.elt1.i.i.i418.i, align 8
  %ap_i.i.i.i.i436.i = and i64 %cand_k.unpack2.i.i.i419.i, -4
  %same_ptr.i.i.i.i437.i = icmp eq i64 %ap_i.i.i.i.i436.i, ptrtoint (ptr @.str.0 to i64)
  br i1 %same_ptr.i.i.i.i437.i, label %found.i.i.i427.i, label %archx_str_eq.exit.i.i.i422.i

archx_str_eq.exit.i.i.i422.i:                     ; preds = %cmp_long.i.i.i.i435.i
  %ap.i.i.i.i439.i = inttoptr i64 %ap_i.i.i.i.i436.i to ptr
  %ap4.i.i.i.i440.i = getelementptr inbounds i8, ptr %ap.i.i.i.i439.i, i64 4
  %bcmp.i.i.i.i442.i = call i32 @bcmp(ptr noundef nonnull dereferenceable(13) %ap4.i.i.i.i440.i, ptr noundef nonnull dereferenceable(13) getelementptr inbounds ([18 x i8], ptr @.str.0, i64 0, i64 4), i64 13)
  %eq_m.i.i.i.i443.i = icmp eq i32 %bcmp.i.i.i.i442.i, 0
  br i1 %eq_m.i.i.i.i443.i, label %found.i.i.i427.i, label %mbit_cont.i.i.i424.i

mbit_cont.i.i.i424.i:                             ; preds = %archx_str_eq.exit.i.i.i422.i, %chk_key.i.i.i408.i
  %mm1.i.i.i425.i = add nsw i32 %mmask.i.i.i406603.i, -1
  %mmask_next.i.i.i426.i = and i32 %mm1.i.i.i425.i, %mmask.i.i.i406603.i
  %has_m.not.i.i.i407.i = icmp eq i32 %mmask_next.i.i.i426.i, 0
  br i1 %has_m.not.i.i.i407.i, label %chk_empty.i.i.i446.i, label %chk_key.i.i.i408.i

chk_empty.i.i.i446.i:                             ; preds = %mbit_cont.i.i.i424.i, %probe.i.i.i396.i
  %need_a.i.i.i447.i = icmp slt i64 %avail.i.i.i399.i, 0
  br i1 %need_a.i.i.i447.i, label %find_a.i.i.i459.i, label %after_a.i.i.i448.i

find_a.i.i.i459.i:                                ; preds = %chk_empty.i.i.i446.i
  %acmp.i.i.i460.i = icmp slt <16 x i8> %grp.i.i.i401.i, zeroinitializer
  %abits16.i.i.i461.i = bitcast <16 x i1> %acmp.i.i.i460.i to i16
  %has_a0.not.i.i.i462.i = icmp eq i16 %abits16.i.i.i461.i, 0
  br i1 %has_a0.not.i.i.i462.i, label %after_a.i.i.i448.i, label %set_a.i.i.i463.i

set_a.i.i.i463.i:                                 ; preds = %find_a.i.i.i459.i
  %31 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i461.i, i1 true), !range !54
  %atz64.i.i.i464.i = zext nneg i16 %31 to i64
  %as_add.i.i.i465.i = add i64 %pos.i.i.i397.i, %atz64.i.i.i464.i
  %aslot.i.i.i466.i = and i64 %as_add.i.i.i465.i, %mask.i.i.i255.i
  br label %after_a.i.i.i448.i

after_a.i.i.i448.i:                               ; preds = %set_a.i.i.i463.i, %find_a.i.i.i459.i, %chk_empty.i.i.i446.i
  %avail_cur.i.i.i449.i = phi i64 [ %avail.i.i.i399.i, %chk_empty.i.i.i446.i ], [ -1, %find_a.i.i.i459.i ], [ %aslot.i.i.i466.i, %set_a.i.i.i463.i ]
  %ecmp.i.i.i450.i = icmp eq <16 x i8> %grp.i.i.i401.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i.i.i451.i = bitcast <16 x i1> %ecmp.i.i.i450.i to i16
  %has_e.not.i.i.i452.i = icmp eq i16 %ebits.i.i.i451.i, 0
  br i1 %has_e.not.i.i.i452.i, label %next_grp.i.i.i455.i, label %not_found_avail.i.i.i453.i

next_grp.i.i.i455.i:                              ; preds = %after_a.i.i.i448.i
  %step_next.i.i.i456.i = add i64 %step.i.i.i398.i, 16
  %padd.i.i.i457.i = add i64 %step_next.i.i.i456.i, %pos.i.i.i397.i
  %pos_next.i.i.i458.i = and i64 %padd.i.i.i457.i, %mask.i.i.i255.i
  br label %probe.i.i.i396.i

found.i.i.i427.i:                                 ; preds = %archx_str_eq.exit.i.i.i422.i, %cmp_long.i.i.i.i435.i
  %f0.i.i.i428.i = insertvalue { i64, i64 } poison, i64 %didx.i.i.i415.i, 0
  %f1.i.i.i429.i = insertvalue { i64, i64 } %f0.i.i.i428.i, i64 %slot.i.i.i412.i, 1
  br label %archx_dict_lookup_str.exit489.i

not_found_avail.i.i.i453.i:                       ; preds = %after_a.i.i.i448.i
  %nf1.i.i.i454.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i.i449.i, 1
  br label %archx_dict_lookup_str.exit489.i

archx_dict_lookup_str.exit489.i:                  ; preds = %not_found_avail.i.i.i453.i, %found.i.i.i427.i, %chk_ctrl.i.i.i247.i, %l_done.i.i.i234.i
  %common.ret.op.i3.i.i430.i = phi { i64, i64 } [ %f1.i.i.i429.i, %found.i.i.i427.i ], [ %nf1.i.i.i454.i, %not_found_avail.i.i.i453.i ], [ { i64 -1, i64 -1 }, %l_done.i.i.i234.i ], [ { i64 -1, i64 -1 }, %chk_ctrl.i.i.i247.i ]
  %didx.i431.i = extractvalue { i64, i64 } %common.ret.op.i3.i.i430.i, 0
  %t182.i = icmp sgt i64 %didx.i431.i, -1
  br i1 %t182.i, label %dget2.hit.55.i, label %dget2.merge.59.i

dget2.hit.55.i:                                   ; preds = %archx_dict_lookup_str.exit489.i
  %t186.i = load ptr, ptr %t26.i, align 8
  %t187.i = getelementptr inbounds i64, ptr %t186.i, i64 %didx.i431.i
  %t188.i = load i64, ptr %t187.i, align 8
  br label %dget2.merge.59.i

dget2.merge.59.i:                                 ; preds = %dget2.hit.55.i, %archx_dict_lookup_str.exit489.i
  %t189.i = phi i64 [ %t188.i, %dget2.hit.55.i ], [ 3, %archx_dict_lookup_str.exit489.i ]
  %t190.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t171.i, i64 %t189.i)
  %t192.i = extractvalue { i64, i1 } %t190.i, 1
  br i1 %t192.i, label %overflow.add.60.i, label %overflow.ok.61.i

overflow.add.60.i:                                ; preds = %dget2.merge.59.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.61.i:                                 ; preds = %dget2.merge.59.i
  %t191.i = extractvalue { i64, i1 } %t190.i, 0
  br label %if.merge.54.i

if.merge.54.i:                                    ; preds = %cmp_long.i.i.i.i302.i, %archx_str_eq.exit.i.i.i289.i, %overflow.ok.61.i
  %var.str_checksum.0.2.i = phi i64 [ %t191.i, %overflow.ok.61.i ], [ %t171.i, %archx_str_eq.exit.i.i.i289.i ], [ %t171.i, %cmp_long.i.i.i.i302.i ]
  br i1 %is_z.i.i.i.i, label %archx_dict_drop_s_i.exit.i, label %dlen.done.64.i

dlen.done.64.i:                                   ; preds = %if.merge.54.i
  %t197.i = load i64, ptr %t25.i, align 8
  %t201604.i = icmp sgt i64 %t197.i, 0
  br i1 %t201604.i, label %foritems.body.66.lr.ph.i, label %archx_dict_drop_s_i.exit.i

foritems.body.66.lr.ph.i:                         ; preds = %dlen.done.64.i
  %t207.i = load ptr, ptr %t26.i, align 8
  br label %foritems.body.66.i

foritems.body.66.i:                               ; preds = %overflow.ok.70.i, %foritems.body.66.lr.ph.i
  %foritems.idx.199.0606.i = phi i64 [ 0, %foritems.body.66.lr.ph.i ], [ %t217.i, %overflow.ok.70.i ]
  %var.str_checksum.0.3605.i = phi i64 [ %var.str_checksum.0.2.i, %foritems.body.66.lr.ph.i ], [ %t214.i, %overflow.ok.70.i ]
  %t210.i = getelementptr inbounds i64, ptr %t207.i, i64 %foritems.idx.199.0606.i
  %t211.i = load i64, ptr %t210.i, align 8
  %t213.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.str_checksum.0.3605.i, i64 %t211.i)
  %t215.i = extractvalue { i64, i1 } %t213.i, 1
  br i1 %t215.i, label %overflow.add.69.i, label %overflow.ok.70.i

overflow.add.69.i:                                ; preds = %foritems.body.66.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.70.i:                                 ; preds = %foritems.body.66.i
  %t214.i = extractvalue { i64, i1 } %t213.i, 0
  %t217.i = add nuw nsw i64 %foritems.idx.199.0606.i, 1
  %exitcond633.not.i = icmp eq i64 %t217.i, %t197.i
  br i1 %exitcond633.not.i, label %body.i.i, label %foritems.body.66.i

body.i.i:                                         ; preds = %overflow.ok.70.i
  %keys.i.i = load ptr, ptr %keys_p.i.i.i.i, align 8
  br label %d_elem.i.i

d_elem.i.i:                                       ; preds = %body.i.i, %archx_str_drop.exit.i.i
  %storemerge5.i.i = phi i64 [ %inext.i.i, %archx_str_drop.exit.i.i ], [ 0, %body.i.i ]
  %t0.i.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i, i64 %storemerge5.i.i
  %t1.unpack.i.i = load i64, ptr %t0.i.i, align 8
  %t1.elt1.i.i = getelementptr inbounds %ArchxStr, ptr %keys.i.i, i64 %storemerge5.i.i, i32 1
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
  %inext.i.i = add nuw nsw i64 %storemerge5.i.i, 1
  %exitcond.not.i.i = icmp eq i64 %inext.i.i, %t197.i
  br i1 %exitcond.not.i.i, label %archx_dict_drop_s_i.exit.i, label %d_elem.i.i

archx_dict_drop_s_i.exit.i:                       ; preds = %archx_str_drop.exit.i.i, %dlen.done.64.i, %if.merge.54.i
  %var.str_checksum.0.3.lcssa654.i = phi i64 [ %var.str_checksum.0.2.i, %if.merge.54.i ], [ %var.str_checksum.0.2.i, %dlen.done.64.i ], [ %t214.i, %archx_str_drop.exit.i.i ]
  %head.i.i = load ptr, ptr %.fca.2.gep.i, align 8
  %empty.i.i = icmp eq ptr %head.i.i, null
  br i1 %empty.i.i, label %archx_region_rewind_root.exit.i, label %archx_region_rewind_root.exit.thread.i

archx_region_rewind_root.exit.i:                  ; preds = %archx_dict_drop_s_i.exit.i
  %t220.i = add nuw nsw i64 %for.r.4.0608.i, 1
  %exitcond634.not.i = icmp eq i64 %t220.i, 120
  br i1 %exitcond634.not.i, label %archx_fn_10_dict_bench_13_run_str_bench.exit, label %archx_region_rewind_root.exit.i.for.body.1.backedge.i_crit_edge

archx_region_rewind_root.exit.i.for.body.1.backedge.i_crit_edge: ; preds = %archx_region_rewind_root.exit.i
  %cur.i.i.i.pre.pre = load ptr, ptr %func.region.i, align 8
  %end.i.i.i.pre.pre = load ptr, ptr %.fca.1.gep.i, align 8
  br label %for.body.1.i.backedge

for.body.1.i.backedge:                            ; preds = %archx_region_rewind_root.exit.i.for.body.1.backedge.i_crit_edge, %archx_region_rewind_root.exit.thread.i
  %end.i.i.i.be = phi ptr [ %end.i.i.i.pre.pre, %archx_region_rewind_root.exit.i.for.body.1.backedge.i_crit_edge ], [ %end.i.i, %archx_region_rewind_root.exit.thread.i ]
  %cur.i.i.i.be = phi ptr [ %cur.i.i.i.pre.pre, %archx_region_rewind_root.exit.i.for.body.1.backedge.i_crit_edge ], [ %data.i.i, %archx_region_rewind_root.exit.thread.i ]
  %for.r.4.0608.i.be = phi i64 [ %t220.i, %archx_region_rewind_root.exit.i.for.body.1.backedge.i_crit_edge ], [ %t220662.i, %archx_region_rewind_root.exit.thread.i ]
  br label %for.body.1.i

archx_region_rewind_root.exit.thread.i:           ; preds = %archx_dict_drop_s_i.exit.i
  %cap_ptr.i.i = getelementptr inbounds i8, ptr %head.i.i, i64 8
  %cap.i.i = load i64, ptr %cap_ptr.i.i, align 8
  %data.i.i = getelementptr inbounds i8, ptr %head.i.i, i64 16
  %end.i.i = getelementptr inbounds i8, ptr %data.i.i, i64 %cap.i.i
  store ptr %data.i.i, ptr %func.region.i, align 8
  store ptr %end.i.i, ptr %.fca.1.gep.i, align 8
  store ptr %head.i.i, ptr %.fca.3.gep.i, align 8
  %t220662.i = add nuw nsw i64 %for.r.4.0608.i, 1
  %exitcond634.not663.i = icmp eq i64 %t220662.i, 120
  br i1 %exitcond634.not663.i, label %loop.i.i, label %for.body.1.i.backedge

loop.i.i:                                         ; preds = %archx_region_rewind_root.exit.thread.i, %loop.i.i
  %cur.i.i = phi ptr [ %next.i.i, %loop.i.i ], [ %head.i.i, %archx_region_rewind_root.exit.thread.i ]
  %next.i.i = load ptr, ptr %cur.i.i, align 8
  call void @free(ptr nonnull %cur.i.i)
  %more.not.i.i = icmp eq ptr %next.i.i, null
  br i1 %more.not.i.i, label %archx_fn_10_dict_bench_13_run_str_bench.exit, label %loop.i.i

archx_fn_10_dict_bench_13_run_str_bench.exit:     ; preds = %archx_region_rewind_root.exit.i, %loop.i.i
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %func.region.i)
  %t117 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %var.str_checksum.0.3.lcssa654.i)
  %hp.i.i113 = call noalias align 16 dereferenceable_or_null(64) ptr @calloc(i64 1, i64 64)
  %hnull.i.i114 = icmp eq ptr %hp.i.i113, null
  br i1 %hnull.i.i114, label %oom.i.i129, label %archx_dict_new.exit.i115

oom.i.i129:                                       ; preds = %archx_fn_10_dict_bench_13_run_str_bench.exit
  call fastcc void @archx_oom_fail()
  unreachable

archx_dict_new.exit.i115:                         ; preds = %archx_fn_10_dict_bench_13_run_str_bench.exit
  %h_meta_gep.i.i = getelementptr inbounds %ArchxDictHdr, ptr %hp.i.i113, i64 0, i32 7
  store i64 34359740416, ptr %h_meta_gep.i.i, align 8
  %hpi.i.i = ptrtoint ptr %hp.i.i113 to i64
  %htag.i.i = or disjoint i64 %hpi.i.i, 1
  %t35.i = getelementptr inbounds %ArchxDictHdr, ptr %hp.i.i113, i64 0, i32 6
  br label %for.body.1.i116

for.cond.10.preheader.i:                          ; preds = %for.body.1.i116
  %ctrl_p.i.i.i = getelementptr inbounds %ArchxDictHdr, ptr %hp.i.i113, i64 0, i32 4
  %mask_p.i.i.i = getelementptr inbounds %ArchxDictHdr, ptr %hp.i.i113, i64 0, i32 2
  %keys_p.i.i.i = getelementptr inbounds %ArchxDictHdr, ptr %hp.i.i113, i64 0, i32 5
  br label %overflow.ok.15.i

for.body.1.i116:                                  ; preds = %for.body.1.i116, %archx_dict_new.exit.i115
  %for.i.2.029.i = phi i64 [ 0, %archx_dict_new.exit.i115 ], [ %t39.i, %for.body.1.i116 ]
  %t7.i = mul nuw nsw i64 %for.i.2.029.i, 17
  %t8.i = add nuw nsw i64 %t7.i, 3
  %32 = trunc i64 %for.i.2.029.i to i32
  %33 = mul nuw nsw i32 %32, 31
  %t22.lhs.trunc.i = add nuw nsw i32 %33, 7
  %t2221.i = urem i32 %t22.lhs.trunc.i, 100000
  %t22.zext.i = zext nneg i32 %t2221.i to i64
  %t30.i117 = call fastcc i64 @archx_dict_upsert_i64(i64 %htag.i.i, i64 %t8.i)
  %t36.i = load ptr, ptr %t35.i, align 16
  %t37.i = getelementptr inbounds i64, ptr %t36.i, i64 %t30.i117
  store i64 %t22.zext.i, ptr %t37.i, align 8
  %t39.i = add nuw nsw i64 %for.i.2.029.i, 1
  %exitcond.not.i118 = icmp eq i64 %t39.i, 32768
  br i1 %exitcond.not.i118, label %for.cond.10.preheader.i, label %for.body.1.i116

overflow.ok.15.i:                                 ; preds = %overflow.ok.19.i, %for.cond.10.preheader.i
  %for.i.41.033.i = phi i64 [ 0, %for.cond.10.preheader.i ], [ %t68.i, %overflow.ok.19.i ]
  %var.popped_sum.40.032.i = phi i64 [ 0, %for.cond.10.preheader.i ], [ %t65.i, %overflow.ok.19.i ]
  %t46.i = mul nuw nsw i64 %for.i.41.033.i, 17
  %t47.i = or disjoint i64 %t46.i, 3
  %ctrl.i.i.i = load ptr, ptr %ctrl_p.i.i.i, align 16
  %c_null.i.i.i = icmp eq ptr %ctrl.i.i.i, null
  br i1 %c_null.i.i.i, label %archx_dict_find_i64.exit.i, label %do_probe.i.i.i

do_probe.i.i.i:                                   ; preds = %overflow.ok.15.i
  %m1.i.i.i = mul i64 %t47.i, -4658895280553007687
  %s2.i.i.i = lshr i64 %m1.i.i.i, 27
  %x2.i.i.i = xor i64 %s2.i.i.i, %m1.i.i.i
  %m2.i.i.i = mul i64 %x2.i.i.i, -7723592293110705685
  %s3.i.i.i = lshr i64 %m2.i.i.i, 31
  %x3.i.i.i = xor i64 %s3.i.i.i, %m2.i.i.i
  %mask.i.i.i = load i64, ptr %mask_p.i.i.i, align 16
  %keys.i.i.i = load ptr, ptr %keys_p.i.i.i, align 8
  %34 = getelementptr i8, ptr %ctrl.i.i.i, i64 %mask.i.i.i
  %idx_base.i.i.i = getelementptr i8, ptr %34, i64 17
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
  %gp.i.i.i = getelementptr inbounds i8, ptr %ctrl.i.i.i, i64 %pos.i.i.i
  %grp.i.i.i = load <16 x i8>, ptr %gp.i.i.i, align 1
  %mcmp.i.i.i = icmp eq <16 x i8> %grp.i.i.i, %h2_vec.i.i.i
  %mbits.i.i.i = bitcast <16 x i1> %mcmp.i.i.i to i16
  %has_m.not.i.i30.i = icmp eq i16 %mbits.i.i.i, 0
  br i1 %has_m.not.i.i30.i, label %chk_empty.i.i.i, label %chk_key.i.i.preheader.i

chk_key.i.i.preheader.i:                          ; preds = %probe.i.i.i
  %mmask0.i.i.i = zext i16 %mbits.i.i.i to i32
  br label %chk_key.i.i.i

chk_key.i.i.i:                                    ; preds = %mbit_cont.i.i.i, %chk_key.i.i.preheader.i
  %mmask.i.i31.i = phi i32 [ %mmask_next.i.i.i, %mbit_cont.i.i.i ], [ %mmask0.i.i.i, %chk_key.i.i.preheader.i ]
  %tz.i.i.i = call i32 @llvm.cttz.i32(i32 %mmask.i.i31.i, i1 true), !range !53
  %tz64.i.i.i = zext nneg i32 %tz.i.i.i to i64
  %s_add.i.i.i = add i64 %pos.i.i.i, %tz64.i.i.i
  %slot.i.i.i = and i64 %s_add.i.i.i, %mask.i.i.i
  %ip.i.i.i = getelementptr inbounds i32, ptr %idx_base.i.i.i, i64 %slot.i.i.i
  %didx32.i.i.i = load i32, ptr %ip.i.i.i, align 4
  %didx.i.i.i = zext i32 %didx32.i.i.i to i64
  %kp.i.i.i = getelementptr inbounds i64, ptr %keys.i.i.i, i64 %didx.i.i.i
  %cand_k.i.i.i = load i64, ptr %kp.i.i.i, align 8
  %eq.i.i.i = icmp eq i64 %cand_k.i.i.i, %t47.i
  br i1 %eq.i.i.i, label %found.i.i.i, label %mbit_cont.i.i.i

mbit_cont.i.i.i:                                  ; preds = %chk_key.i.i.i
  %mm1.i.i.i = add nsw i32 %mmask.i.i31.i, -1
  %mmask_next.i.i.i = and i32 %mm1.i.i.i, %mmask.i.i31.i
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
  %35 = call i16 @llvm.cttz.i16(i16 %abits16.i.i.i, i1 true), !range !54
  %atz64.i.i.i = zext nneg i16 %35 to i64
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
  br label %archx_dict_find_i64.exit.i

not_found_avail.i.i.i:                            ; preds = %after_a.i.i.i
  %nf1.i.i.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i.i.i, 1
  br label %archx_dict_find_i64.exit.i

archx_dict_find_i64.exit.i:                       ; preds = %not_found_avail.i.i.i, %found.i.i.i, %overflow.ok.15.i
  %common.ret.op.i.i.i119 = phi { i64, i64 } [ %f1.i.i.i, %found.i.i.i ], [ %nf1.i.i.i, %not_found_avail.i.i.i ], [ { i64 -1, i64 -1 }, %overflow.ok.15.i ]
  %t53.i = extractvalue { i64, i64 } %common.ret.op.i.i.i119, 0
  %t55.i = icmp sgt i64 %t53.i, -1
  br i1 %t55.i, label %dpop.hit.16.i, label %dpop.miss.17.i

dpop.miss.17.i:                                   ; preds = %archx_dict_find_i64.exit.i
  call fastcc void @archx_key_fail()
  unreachable

dpop.hit.16.i:                                    ; preds = %archx_dict_find_i64.exit.i
  %t54.i = extractvalue { i64, i64 } %common.ret.op.i.i.i119, 1
  %t61.i = load ptr, ptr %t35.i, align 16
  %t62.i = getelementptr inbounds i64, ptr %t61.i, i64 %t53.i
  %t63.i120 = load i64, ptr %t62.i, align 8
  %len.i.i = load i64, ptr %hp.i.i113, align 16
  %mask.i.i = load i64, ptr %mask_p.i.i.i, align 16
  %keys.i.i121 = load ptr, ptr %keys_p.i.i.i, align 8
  %meta.i.i = load i64, ptr %h_meta_gep.i.i, align 8
  %36 = getelementptr i8, ptr %ctrl.i.i.i, i64 %mask.i.i
  %idx_base.i.i = getelementptr i8, ptr %36, i64 17
  %sp_ip.i.i = getelementptr inbounds i32, ptr %idx_base.i.i, i64 %t54.i
  %d_idx32.i.i = load i32, ptr %sp_ip.i.i, align 4
  %d_idx.i.i = zext i32 %d_idx32.i.i to i64
  %p.i.i.i = getelementptr inbounds i8, ptr %ctrl.i.i.i, i64 %t54.i
  store i8 -2, ptr %p.i.i.i, align 1
  %mir.i.i.i = icmp ult i64 %t54.i, 16
  br i1 %mir.i.i.i, label %do_mir.i.i.i, label %archx_dict_set_ctrl.exit.i.i

do_mir.i.i.i:                                     ; preds = %dpop.hit.16.i
  %37 = getelementptr i8, ptr %36, i64 1
  %mp.i.i.i = getelementptr i8, ptr %37, i64 %t54.i
  store i8 -2, ptr %mp.i.i.i, align 1
  br label %archx_dict_set_ctrl.exit.i.i

archx_dict_set_ctrl.exit.i.i:                     ; preds = %do_mir.i.i.i, %dpop.hit.16.i
  %last.i.i = add i64 %len.i.i, -1
  store i64 %last.i.i, ptr %hp.i.i113, align 16
  %need_swap.i.i = icmp sgt i64 %last.i.i, %d_idx.i.i
  br i1 %need_swap.i.i, label %do_swap.i.i, label %archx_dict_erase_slot.exit.i

do_swap.i.i:                                      ; preds = %archx_dict_set_ctrl.exit.i.i
  %kind.i.i = and i64 %meta.i.i, 255
  %ksz_sh.i.i = lshr i64 %meta.i.i, 8
  %ksz.i.i = and i64 %ksz_sh.i.i, 16777215
  %kd_off.i.i = mul nuw nsw i64 %ksz.i.i, %d_idx.i.i
  %kl_off.i.i = mul i64 %ksz.i.i, %last.i.i
  %kd_p.i.i = getelementptr inbounds i8, ptr %keys.i.i121, i64 %kd_off.i.i
  %kl_p.i.i = getelementptr inbounds i8, ptr %keys.i.i121, i64 %kl_off.i.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %kd_p.i.i, ptr nonnull align 1 %kl_p.i.i, i64 %ksz.i.i, i1 false)
  %has_v.not.i.i = icmp ult i64 %meta.i.i, 4294967296
  br i1 %has_v.not.i.i, label %fix_sparse.i.i, label %swap_v.i.i

swap_v.i.i:                                       ; preds = %do_swap.i.i
  %vsz.i.i = lshr i64 %meta.i.i, 32
  %vd_off.i.i = mul nuw i64 %vsz.i.i, %d_idx.i.i
  %vl_off.i.i = mul i64 %vsz.i.i, %last.i.i
  %vd_p.i.i = getelementptr inbounds i8, ptr %t61.i, i64 %vd_off.i.i
  %vl_p.i.i = getelementptr inbounds i8, ptr %t61.i, i64 %vl_off.i.i
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %vd_p.i.i, ptr nonnull align 1 %vl_p.i.i, i64 %vsz.i.i, i1 false)
  br label %fix_sparse.i.i

fix_sparse.i.i:                                   ; preds = %swap_v.i.i, %do_swap.i.i
  %h.i.i = call fastcc i64 @archx_dict_key_hash_at(ptr %keys.i.i121, i64 %d_idx.i.i, i64 %kind.i.i)
  %h2_64.i.i = lshr i64 %h.i.i, 57
  %h2.i.i = trunc i64 %h2_64.i.i to i8
  %h2_ins.i.i = insertelement <16 x i8> poison, i8 %h2.i.i, i64 0
  %h2_vec.i.i = shufflevector <16 x i8> %h2_ins.i.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %last32.i.i = trunc i64 %last.i.i to i32
  br label %fprobe.i.i

fprobe.i.i:                                       ; preds = %fnext_grp.i.i, %fix_sparse.i.i
  %h.pn.i.i = phi i64 [ %h.i.i, %fix_sparse.i.i ], [ %padd.i.i, %fnext_grp.i.i ]
  %step.i.i = phi i64 [ 0, %fix_sparse.i.i ], [ %step_next.i.i, %fnext_grp.i.i ]
  %pos.i.i = and i64 %h.pn.i.i, %mask.i.i
  %gp.i.i = getelementptr inbounds i8, ptr %ctrl.i.i.i, i64 %pos.i.i
  %grp.i.i = load <16 x i8>, ptr %gp.i.i, align 1
  %mcmp.i.i = icmp eq <16 x i8> %grp.i.i, %h2_vec.i.i
  %mbits.i.i = bitcast <16 x i1> %mcmp.i.i to i16
  %has_m.not1.i.i = icmp eq i16 %mbits.i.i, 0
  br i1 %has_m.not1.i.i, label %fnext_grp.i.i, label %fchk.preheader.i.i

fchk.preheader.i.i:                               ; preds = %fprobe.i.i
  %mmask0.i.i = zext i16 %mbits.i.i to i32
  br label %fchk.i.i

fchk.i.i:                                         ; preds = %fbit_cont.i.i, %fchk.preheader.i.i
  %mmask2.i.i = phi i32 [ %mmask_next.i.i, %fbit_cont.i.i ], [ %mmask0.i.i, %fchk.preheader.i.i ]
  %tz.i.i = call i32 @llvm.cttz.i32(i32 %mmask2.i.i, i1 true), !range !53
  %tz64.i.i = zext nneg i32 %tz.i.i to i64
  %s_add.i.i = add i64 %pos.i.i, %tz64.i.i
  %cand.i.i = and i64 %s_add.i.i, %mask.i.i
  %cip.i.i = getelementptr inbounds i32, ptr %idx_base.i.i, i64 %cand.i.i
  %cv.i.i = load i32, ptr %cip.i.i, align 4
  %hit.i.i = icmp eq i32 %cv.i.i, %last32.i.i
  br i1 %hit.i.i, label %fupdate.i.i, label %fbit_cont.i.i

fbit_cont.i.i:                                    ; preds = %fchk.i.i
  %mm1.i.i = add nsw i32 %mmask2.i.i, -1
  %mmask_next.i.i = and i32 %mm1.i.i, %mmask2.i.i
  %has_m.not.i.i = icmp eq i32 %mmask_next.i.i, 0
  br i1 %has_m.not.i.i, label %fnext_grp.i.i, label %fchk.i.i

fnext_grp.i.i:                                    ; preds = %fbit_cont.i.i, %fprobe.i.i
  %step_next.i.i = add i64 %step.i.i, 16
  %padd.i.i = add i64 %step_next.i.i, %pos.i.i
  br label %fprobe.i.i

fupdate.i.i:                                      ; preds = %fchk.i.i
  %cip.i.i.le = getelementptr inbounds i32, ptr %idx_base.i.i, i64 %cand.i.i
  store i32 %d_idx32.i.i, ptr %cip.i.i.le, align 4
  br label %archx_dict_erase_slot.exit.i

archx_dict_erase_slot.exit.i:                     ; preds = %fupdate.i.i, %archx_dict_set_ctrl.exit.i.i
  %t64.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.popped_sum.40.032.i, i64 %t63.i120)
  %t66.i = extractvalue { i64, i1 } %t64.i, 1
  br i1 %t66.i, label %overflow.add.18.i, label %overflow.ok.19.i

overflow.add.18.i:                                ; preds = %archx_dict_erase_slot.exit.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.19.i:                                 ; preds = %archx_dict_erase_slot.exit.i
  %t65.i = extractvalue { i64, i1 } %t64.i, 0
  %t68.i = add nuw nsw i64 %for.i.41.033.i, 4
  %t44.i122 = icmp ult i64 %for.i.41.033.i, 32764
  br i1 %t44.i122, label %overflow.ok.15.i, label %for.body.21.i

for.body.21.i:                                    ; preds = %overflow.ok.19.i, %for.body.21.i
  %for.j.69.034.i = phi i64 [ %t93.i, %for.body.21.i ], [ 0, %overflow.ok.19.i ]
  %t74.i = mul nuw nsw i64 %for.j.69.034.i, 13
  %t75.i = add nuw nsw i64 %t74.i, 1000000
  %t80.i = mul nuw nsw i64 %for.j.69.034.i, 5
  %t81.i = add nuw nsw i64 %t80.i, 1
  %t84.i = call fastcc i64 @archx_dict_upsert_i64(i64 %htag.i.i, i64 %t75.i)
  %t90.i = load ptr, ptr %t35.i, align 16
  %t91.i = getelementptr inbounds i64, ptr %t90.i, i64 %t84.i
  store i64 %t81.i, ptr %t91.i, align 8
  %t93.i = add nuw nsw i64 %for.j.69.034.i, 1
  %exitcond43.not.i = icmp eq i64 %t93.i, 8192
  br i1 %exitcond43.not.i, label %dlen.load.29.i, label %for.body.21.i

dlen.load.29.i:                                   ; preds = %for.body.21.i
  %t99.i = load i64, ptr %hp.i.i113, align 16
  %t101.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t65.i, i64 %t99.i)
  %t103.i = extractvalue { i64, i1 } %t101.i, 1
  br i1 %t103.i, label %overflow.add.31.i128, label %overflow.ok.32.i124

overflow.add.31.i128:                             ; preds = %dlen.load.29.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.32.i124:                              ; preds = %dlen.load.29.i
  %t102.i = extractvalue { i64, i1 } %t101.i, 0
  %t11735.i = icmp sgt i64 %t99.i, 0
  %t123.i = load ptr, ptr %t35.i, align 16
  %t122.i = load ptr, ptr %keys_p.i.i.i, align 8
  br label %dlen.load.38.i

dlen.load.38.i:                                   ; preds = %for.step.35.i, %overflow.ok.32.i124
  %for._pass.105.039.i = phi i64 [ 0, %overflow.ok.32.i124 ], [ %t151.i, %for.step.35.i ]
  %var.int_checksum.104.038.i = phi i64 [ %t102.i, %overflow.ok.32.i124 ], [ %var.int_checksum.104.1.lcssa.i, %for.step.35.i ]
  br i1 %t11735.i, label %mod.ok.45.i, label %for.step.35.i

mod.ok.45.i:                                      ; preds = %dlen.load.38.i, %overflow.ok.49.i
  %foritems.idx.115.037.i = phi i64 [ %t149.i, %overflow.ok.49.i ], [ 0, %dlen.load.38.i ]
  %var.int_checksum.104.136.i = phi i64 [ %t146.i, %overflow.ok.49.i ], [ %var.int_checksum.104.038.i, %dlen.load.38.i ]
  %t126.i = getelementptr inbounds i64, ptr %t123.i, i64 %foritems.idx.115.037.i
  %t127.i126 = load i64, ptr %t126.i, align 8
  %t124.i = getelementptr inbounds i64, ptr %t122.i, i64 %foritems.idx.115.037.i
  %t125.i = load i64, ptr %t124.i, align 8
  %t134.i = srem i64 %t125.i, 997
  %t136.i = icmp slt i64 %t134.i, 0
  %t140.i127 = select i1 %t136.i, i64 997, i64 0
  %t141.i = add nsw i64 %t140.i127, %t134.i
  %t142.i = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t141.i, i64 %t127.i126)
  %t144.i = extractvalue { i64, i1 } %t142.i, 1
  br i1 %t144.i, label %overflow.mul.46.i, label %overflow.ok.47.i

overflow.mul.46.i:                                ; preds = %mod.ok.45.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.47.i:                                 ; preds = %mod.ok.45.i
  %t143.i = extractvalue { i64, i1 } %t142.i, 0
  %t145.i = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %var.int_checksum.104.136.i, i64 %t143.i)
  %t147.i = extractvalue { i64, i1 } %t145.i, 1
  br i1 %t147.i, label %overflow.add.48.i, label %overflow.ok.49.i

overflow.add.48.i:                                ; preds = %overflow.ok.47.i
  call fastcc void @archx_int_overflow_fail()
  unreachable

overflow.ok.49.i:                                 ; preds = %overflow.ok.47.i
  %t146.i = extractvalue { i64, i1 } %t145.i, 0
  %t149.i = add nuw nsw i64 %foritems.idx.115.037.i, 1
  %exitcond44.not.i = icmp eq i64 %t149.i, %t99.i
  br i1 %exitcond44.not.i, label %for.step.35.i, label %mod.ok.45.i

for.step.35.i:                                    ; preds = %overflow.ok.49.i, %dlen.load.38.i
  %var.int_checksum.104.1.lcssa.i = phi i64 [ %var.int_checksum.104.038.i, %dlen.load.38.i ], [ %t146.i, %overflow.ok.49.i ]
  %t151.i = add nuw nsw i64 %for._pass.105.039.i, 1
  %exitcond45.not.i = icmp eq i64 %t151.i, 40
  br i1 %exitcond45.not.i, label %archx_fn_10_dict_bench_13_run_int_bench.exit, label %dlen.load.38.i

archx_fn_10_dict_bench_13_run_int_bench.exit:     ; preds = %for.step.35.i
  %ctrl.i20.i = load ptr, ptr %ctrl_p.i.i.i, align 16
  call void @free(ptr %ctrl.i20.i)
  call void @free(ptr %t122.i)
  call void @free(ptr %t123.i)
  call void @free(ptr %hp.i.i113)
  %t119 = call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 %var.int_checksum.104.1.lcssa.i)
  br label %loop.i

loop.i:                                           ; preds = %archx_fn_10_dict_bench_13_run_int_bench.exit, %archx_str_drop.exit.i137
  %i.i = phi i64 [ %inext.i, %archx_str_drop.exit.i137 ], [ 0, %archx_fn_10_dict_bench_13_run_int_bench.exit ]
  %ep.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.3, i64 %i.i
  %t0.unpack.i = load i64, ptr %ep.i, align 8
  %t0.elt1.i = getelementptr inbounds %ArchxStr, ptr %var.vocab.4.sroa.26.3, i64 %i.i, i32 1
  %t0.unpack2.i = load i64, ptr %t0.elt1.i, align 8
  %len.i.i130 = and i64 %t0.unpack.i, 4294967295
  %long.i.i = icmp ult i64 %len.i.i130, 13
  %tag.i.i131 = and i64 %t0.unpack2.i, 1
  %owned.not.i.i132 = icmp eq i64 %tag.i.i131, 0
  %or.cond.i133 = select i1 %long.i.i, i1 true, i1 %owned.not.i.i132
  br i1 %or.cond.i133, label %archx_str_drop.exit.i137, label %do_free.i.i134

do_free.i.i134:                                   ; preds = %loop.i
  %raw.i.i135 = and i64 %t0.unpack2.i, -2
  %ptr.i.i136 = inttoptr i64 %raw.i.i135 to ptr
  call void @free(ptr %ptr.i.i136)
  br label %archx_str_drop.exit.i137

archx_str_drop.exit.i137:                         ; preds = %do_free.i.i134, %loop.i
  %inext.i = add nuw nsw i64 %i.i, 1
  %exitcond.not.i138 = icmp eq i64 %i.i, 1023
  br i1 %exitcond.not.i138, label %check.free.i, label %loop.i

check.free.i:                                     ; preds = %archx_str_drop.exit.i137
  %is_heap.i = icmp sgt i64 %var.vocab.4.sroa.13.3, 0
  br i1 %is_heap.i, label %do.free.i, label %archx_vec_drop_s.exit

do.free.i:                                        ; preds = %check.free.i
  call void @free(ptr nonnull %var.vocab.4.sroa.26.3)
  br label %archx_vec_drop_s.exit

archx_vec_drop_s.exit:                            ; preds = %check.free.i, %do.free.i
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

; Function Attrs: cold noreturn nounwind
declare void @exit(i32) local_unnamed_addr #2

; Function Attrs: nofree nounwind
declare noundef i32 @sprintf(ptr noalias nocapture noundef writeonly, ptr nocapture noundef readonly, ...) local_unnamed_addr #3

; Function Attrs: nofree norecurse nosync nounwind memory(read, inaccessiblemem: none)
define private fastcc i64 @archx_dict_key_hash_at(ptr nocapture readonly %keys, i64 %idx, i64 %kind) unnamed_addr #11 {
entry:
  %is0 = icmp eq i64 %kind, 0
  br i1 %is0, label %k_i64, label %k_str

common.ret:                                       ; preds = %l_done.i, %sso_mix.i, %k_i64
  %x1.i.i.sink = phi i64 [ %x1.i.i, %l_done.i ], [ %x1.i11.i, %sso_mix.i ], [ %x1.i, %k_i64 ]
  %m1.i.i = mul i64 %x1.i.i.sink, -4658895280553007687
  %s2.i.i = lshr i64 %m1.i.i, 27
  %x2.i.i = xor i64 %s2.i.i, %m1.i.i
  %m2.i.i = mul i64 %x2.i.i, -7723592293110705685
  %s3.i.i = lshr i64 %m2.i.i, 31
  %x3.i.i = xor i64 %s3.i.i, %m2.i.i
  ret i64 %x3.i.i

k_i64:                                            ; preds = %entry
  %pi = getelementptr inbounds i64, ptr %keys, i64 %idx
  %vi = load i64, ptr %pi, align 8
  %s1.i = lshr i64 %vi, 30
  %x1.i = xor i64 %s1.i, %vi
  br label %common.ret

k_str:                                            ; preds = %entry
  %ps = getelementptr inbounds %ArchxStr, ptr %keys, i64 %idx
  %vs.unpack = load i64, ptr %ps, align 8
  %vs.elt1 = getelementptr inbounds %ArchxStr, ptr %keys, i64 %idx, i32 1
  %vs.unpack2 = load i64, ptr %vs.elt1, align 8
  %len.i = and i64 %vs.unpack, 4294967295
  %short.i = icmp ult i64 %len.i, 13
  br i1 %short.i, label %sso_hash.i, label %l_body.i.preheader

sso_hash.i:                                       ; preds = %k_str
  %p0_raw.i = lshr i64 %vs.unpack, 32
  %le4.i = icmp ult i64 %len.i, 5
  br i1 %le4.i, label %sso_le4.i, label %sso_gt4.i

sso_le4.i:                                        ; preds = %sso_hash.i
  %sh0.i = shl nuw nsw i64 %len.i, 3
  %notmask1.i = shl nsw i64 -1, %sh0.i
  %m0.i = xor i64 %notmask1.i, -1
  %p0_4.i = and i64 %p0_raw.i, %m0.i
  br label %sso_mix.i

sso_gt4.i:                                        ; preds = %sso_hash.i
  %eq12.i = icmp eq i64 %len.i, 12
  br i1 %eq12.i, label %sso_mix.i, label %sso_mid.i

sso_mid.i:                                        ; preds = %sso_gt4.i
  %rem.i = shl nuw nsw i64 %len.i, 3
  %sh1.i = add nsw i64 %rem.i, -32
  %notmask.i = shl nsw i64 -1, %sh1.i
  %m1.i4 = xor i64 %notmask.i, -1
  %p1_m.i = and i64 %vs.unpack2, %m1.i4
  br label %sso_mix.i

sso_mix.i:                                        ; preds = %sso_mid.i, %sso_gt4.i, %sso_le4.i
  %p0.i = phi i64 [ %p0_4.i, %sso_le4.i ], [ %p0_raw.i, %sso_mid.i ], [ %p0_raw.i, %sso_gt4.i ]
  %p1.i = phi i64 [ 0, %sso_le4.i ], [ %p1_m.i, %sso_mid.i ], [ %vs.unpack2, %sso_gt4.i ]
  %a0.i = mul i64 %p0.i, -7046029254386353131
  %a1.i = mul i64 %p1.i, -4417276706812531889
  %ax.i = xor i64 %a1.i, %a0.i
  %s1.i10.i = lshr i64 %ax.i, 30
  %0 = xor i64 %len.i, %s1.i10.i
  %x1.i11.i = xor i64 %0, %ax.i
  br label %common.ret

l_body.i.preheader:                               ; preds = %k_str
  %raw.i = and i64 %vs.unpack2, -4
  %ptr.i = inttoptr i64 %raw.i to ptr
  %seed.i = mul i64 %len.i, -7046029254386353131
  %1 = add nsw i64 %len.i, -8
  %2 = icmp ult i64 %1, 8
  br i1 %2, label %l_tail_cond.i.preheader.unr-lcssa, label %l_body.i.preheader.new

l_body.i.preheader.new:                           ; preds = %l_body.i.preheader
  %3 = lshr i64 %1, 3
  %4 = add nuw nsw i64 %3, 1
  %unroll_iter = and i64 %4, 4611686018427387902
  br label %l_body.i

l_tail_cond.i.preheader.unr-lcssa:                ; preds = %l_body.i, %l_body.i.preheader
  %acc_next.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader ], [ %acc_next.i.1, %l_body.i ]
  %idx_next.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader ], [ %idx_next.i.1, %l_body.i ]
  %acc.i7.unr = phi i64 [ %seed.i, %l_body.i.preheader ], [ %acc_next.i.1, %l_body.i ]
  %idx.i6.unr = phi i64 [ 0, %l_body.i.preheader ], [ %idx_next.i.1, %l_body.i ]
  %5 = and i64 %1, 8
  %lcmp.mod.not.not = icmp eq i64 %5, 0
  br i1 %lcmp.mod.not.not, label %l_body.i.epil, label %l_tail_cond.i.preheader

l_body.i.epil:                                    ; preds = %l_tail_cond.i.preheader.unr-lcssa
  %lp.i.epil = getelementptr inbounds i8, ptr %ptr.i, i64 %idx.i6.unr
  %lane.i.epil = load i64, ptr %lp.i.epil, align 4
  %lm.i.epil = mul i64 %lane.i.epil, -4417276706812531889
  %lx.i.epil = xor i64 %lm.i.epil, %acc.i7.unr
  %s1.i2.i.epil = lshr i64 %lx.i.epil, 30
  %x1.i3.i.epil = xor i64 %s1.i2.i.epil, %lx.i.epil
  %m1.i4.i.epil = mul i64 %x1.i3.i.epil, -4658895280553007687
  %s2.i5.i.epil = lshr i64 %m1.i4.i.epil, 27
  %x2.i6.i.epil = xor i64 %s2.i5.i.epil, %m1.i4.i.epil
  %m2.i7.i.epil = mul i64 %x2.i6.i.epil, -7723592293110705685
  %s3.i8.i.epil = lshr i64 %m2.i7.i.epil, 31
  %x3.i9.i.epil = xor i64 %s3.i8.i.epil, %m2.i7.i.epil
  %acc_next.i.epil = add i64 %x3.i9.i.epil, %idx.i6.unr
  %idx_next.i.epil = add nuw nsw i64 %idx.i6.unr, 8
  br label %l_tail_cond.i.preheader

l_tail_cond.i.preheader:                          ; preds = %l_tail_cond.i.preheader.unr-lcssa, %l_body.i.epil
  %acc_next.i.lcssa = phi i64 [ %acc_next.i.lcssa.ph, %l_tail_cond.i.preheader.unr-lcssa ], [ %acc_next.i.epil, %l_body.i.epil ]
  %idx_next.i.lcssa = phi i64 [ %idx_next.i.lcssa.ph, %l_tail_cond.i.preheader.unr-lcssa ], [ %idx_next.i.epil, %l_body.i.epil ]
  %tmore.i9 = icmp ult i64 %idx_next.i.lcssa, %len.i
  br i1 %tmore.i9, label %l_tail_body.i.preheader, label %l_done.i

l_tail_body.i.preheader:                          ; preds = %l_tail_cond.i.preheader
  %6 = sub i64 %vs.unpack, %idx_next.i.lcssa
  %xtraiter17 = and i64 %6, 3
  %lcmp.mod18.not = icmp eq i64 %xtraiter17, 0
  br i1 %lcmp.mod18.not, label %l_tail_body.i.prol.loopexit, label %l_tail_body.i.prol

l_tail_body.i.prol:                               ; preds = %l_tail_body.i.preheader, %l_tail_body.i.prol
  %tacc.i11.prol = phi i64 [ %tacc_next.i.prol, %l_tail_body.i.prol ], [ %acc_next.i.lcssa, %l_tail_body.i.preheader ]
  %ti.i10.prol = phi i64 [ %ti_next.i.prol, %l_tail_body.i.prol ], [ %idx_next.i.lcssa, %l_tail_body.i.preheader ]
  %prol.iter = phi i64 [ %prol.iter.next, %l_tail_body.i.prol ], [ 0, %l_tail_body.i.preheader ]
  %tp.i.prol = getelementptr inbounds i8, ptr %ptr.i, i64 %ti.i10.prol
  %tb.i.prol = load i8, ptr %tp.i.prol, align 1
  %tz.i.prol = zext i8 %tb.i.prol to i64
  %tx.i.prol = xor i64 %tacc.i11.prol, %tz.i.prol
  %tacc_next.i.prol = mul i64 %tx.i.prol, 1099511628211
  %ti_next.i.prol = add nuw nsw i64 %ti.i10.prol, 1
  %prol.iter.next = add i64 %prol.iter, 1
  %prol.iter.cmp.not = icmp eq i64 %prol.iter.next, %xtraiter17
  br i1 %prol.iter.cmp.not, label %l_tail_body.i.prol.loopexit, label %l_tail_body.i.prol, !llvm.loop !56

l_tail_body.i.prol.loopexit:                      ; preds = %l_tail_body.i.prol, %l_tail_body.i.preheader
  %tacc_next.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.preheader ], [ %tacc_next.i.prol, %l_tail_body.i.prol ]
  %tacc.i11.unr = phi i64 [ %acc_next.i.lcssa, %l_tail_body.i.preheader ], [ %tacc_next.i.prol, %l_tail_body.i.prol ]
  %ti.i10.unr = phi i64 [ %idx_next.i.lcssa, %l_tail_body.i.preheader ], [ %ti_next.i.prol, %l_tail_body.i.prol ]
  %7 = sub i64 %idx_next.i.lcssa, %len.i
  %8 = icmp ugt i64 %7, -4
  br i1 %8, label %l_done.i, label %l_tail_body.i.preheader.new

l_tail_body.i.preheader.new:                      ; preds = %l_tail_body.i.prol.loopexit
  %invariant.gep = getelementptr i8, ptr %ptr.i, i64 1
  %invariant.gep19 = getelementptr i8, ptr %ptr.i, i64 2
  %invariant.gep21 = getelementptr i8, ptr %ptr.i, i64 3
  br label %l_tail_body.i

l_body.i:                                         ; preds = %l_body.i, %l_body.i.preheader.new
  %acc.i7 = phi i64 [ %seed.i, %l_body.i.preheader.new ], [ %acc_next.i.1, %l_body.i ]
  %idx.i6 = phi i64 [ 0, %l_body.i.preheader.new ], [ %idx_next.i.1, %l_body.i ]
  %niter = phi i64 [ 0, %l_body.i.preheader.new ], [ %niter.next.1, %l_body.i ]
  %lp.i = getelementptr inbounds i8, ptr %ptr.i, i64 %idx.i6
  %lane.i = load i64, ptr %lp.i, align 4
  %lm.i = mul i64 %lane.i, -4417276706812531889
  %lx.i = xor i64 %lm.i, %acc.i7
  %s1.i2.i = lshr i64 %lx.i, 30
  %x1.i3.i = xor i64 %s1.i2.i, %lx.i
  %m1.i4.i = mul i64 %x1.i3.i, -4658895280553007687
  %s2.i5.i = lshr i64 %m1.i4.i, 27
  %x2.i6.i = xor i64 %s2.i5.i, %m1.i4.i
  %m2.i7.i = mul i64 %x2.i6.i, -7723592293110705685
  %s3.i8.i = lshr i64 %m2.i7.i, 31
  %x3.i9.i = xor i64 %s3.i8.i, %m2.i7.i
  %acc_next.i = add i64 %x3.i9.i, %idx.i6
  %idx_next.i = or disjoint i64 %idx.i6, 8
  %lp.i.1 = getelementptr inbounds i8, ptr %ptr.i, i64 %idx_next.i
  %lane.i.1 = load i64, ptr %lp.i.1, align 4
  %lm.i.1 = mul i64 %lane.i.1, -4417276706812531889
  %lx.i.1 = xor i64 %lm.i.1, %acc_next.i
  %s1.i2.i.1 = lshr i64 %lx.i.1, 30
  %x1.i3.i.1 = xor i64 %s1.i2.i.1, %lx.i.1
  %m1.i4.i.1 = mul i64 %x1.i3.i.1, -4658895280553007687
  %s2.i5.i.1 = lshr i64 %m1.i4.i.1, 27
  %x2.i6.i.1 = xor i64 %s2.i5.i.1, %m1.i4.i.1
  %m2.i7.i.1 = mul i64 %x2.i6.i.1, -7723592293110705685
  %s3.i8.i.1 = lshr i64 %m2.i7.i.1, 31
  %x3.i9.i.1 = xor i64 %s3.i8.i.1, %m2.i7.i.1
  %acc_next.i.1 = add i64 %x3.i9.i.1, %idx_next.i
  %idx_next.i.1 = add nuw nsw i64 %idx.i6, 16
  %niter.next.1 = add i64 %niter, 2
  %niter.ncmp.1.not = icmp eq i64 %niter.next.1, %unroll_iter
  br i1 %niter.ncmp.1.not, label %l_tail_cond.i.preheader.unr-lcssa, label %l_body.i

l_tail_body.i:                                    ; preds = %l_tail_body.i, %l_tail_body.i.preheader.new
  %tacc.i11 = phi i64 [ %tacc.i11.unr, %l_tail_body.i.preheader.new ], [ %tacc_next.i.3, %l_tail_body.i ]
  %ti.i10 = phi i64 [ %ti.i10.unr, %l_tail_body.i.preheader.new ], [ %ti_next.i.3, %l_tail_body.i ]
  %tp.i = getelementptr inbounds i8, ptr %ptr.i, i64 %ti.i10
  %tb.i = load i8, ptr %tp.i, align 1
  %tz.i = zext i8 %tb.i to i64
  %tx.i = xor i64 %tacc.i11, %tz.i
  %tacc_next.i = mul i64 %tx.i, 1099511628211
  %gep = getelementptr i8, ptr %invariant.gep, i64 %ti.i10
  %tb.i.1 = load i8, ptr %gep, align 1
  %tz.i.1 = zext i8 %tb.i.1 to i64
  %tx.i.1 = xor i64 %tacc_next.i, %tz.i.1
  %tacc_next.i.1 = mul i64 %tx.i.1, 1099511628211
  %gep20 = getelementptr i8, ptr %invariant.gep19, i64 %ti.i10
  %tb.i.2 = load i8, ptr %gep20, align 1
  %tz.i.2 = zext i8 %tb.i.2 to i64
  %tx.i.2 = xor i64 %tacc_next.i.1, %tz.i.2
  %tacc_next.i.2 = mul i64 %tx.i.2, 1099511628211
  %gep22 = getelementptr i8, ptr %invariant.gep21, i64 %ti.i10
  %tb.i.3 = load i8, ptr %gep22, align 1
  %tz.i.3 = zext i8 %tb.i.3 to i64
  %tx.i.3 = xor i64 %tacc_next.i.2, %tz.i.3
  %tacc_next.i.3 = mul i64 %tx.i.3, 1099511628211
  %ti_next.i.3 = add nuw nsw i64 %ti.i10, 4
  %exitcond.not.3 = icmp eq i64 %ti_next.i.3, %len.i
  br i1 %exitcond.not.3, label %l_done.i, label %l_tail_body.i

l_done.i:                                         ; preds = %l_tail_body.i.prol.loopexit, %l_tail_body.i, %l_tail_cond.i.preheader
  %tacc.i.lcssa = phi i64 [ %acc_next.i.lcssa, %l_tail_cond.i.preheader ], [ %tacc_next.i.lcssa.unr, %l_tail_body.i.prol.loopexit ], [ %tacc_next.i.3, %l_tail_body.i ]
  %s1.i.i = lshr i64 %tacc.i.lcssa, 30
  %x1.i.i = xor i64 %s1.i.i, %tacc.i.lcssa
  br label %common.ret
}

; Function Attrs: noinline nounwind
define private fastcc void @archx_dict_grow(ptr nocapture %hdr) unnamed_addr #1 {
entry:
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
  %kind = and i64 %meta, 255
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
  br i1 %has_old_k, label %alloc_done.thread, label %alloc_done.thread66

alloc_done.thread66:                              ; preds = %archx_region_alloc.exit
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
  %more50 = icmp sgt i64 %len, 0
  br i1 %more50, label %rehash_item.lr.ph, label %rehash_done

rehash_item.lr.ph:                                ; preds = %alloc_done.thread, %alloc_done
  %new_vals64 = phi ptr [ %common.ret.op.i, %alloc_done.thread ], [ %new_vals, %alloc_done ]
  %new_keys61 = phi ptr [ %common.ret.op.i16, %alloc_done.thread ], [ %new_keys, %alloc_done ]
  %new_ctrl59 = phi ptr [ %common.ret.op.i36, %alloc_done.thread ], [ %new_ctrl, %alloc_done ]
  %idx_base65 = getelementptr inbounds i8, ptr %new_ctrl59, i64 %ctrl_init_len
  %0 = getelementptr i8, ptr %new_ctrl59, i64 %new_scap
  br label %rehash_item

rehash_item:                                      ; preds = %rehash_item.lr.ph, %archx_dict_set_ctrl.exit
  %i51 = phi i64 [ 0, %rehash_item.lr.ph ], [ %i_next, %archx_dict_set_ctrl.exit ]
  %h = tail call fastcc i64 @archx_dict_key_hash_at(ptr nonnull %new_keys61, i64 %i51, i64 %kind)
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %pos41 = and i64 %h, %new_mask
  %gp42 = getelementptr inbounds i8, ptr %new_ctrl59, i64 %pos41
  %grp43 = load <16 x i8>, ptr %gp42, align 1
  %ecmp44 = icmp eq <16 x i8> %grp43, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits45 = bitcast <16 x i1> %ecmp44 to i16
  %has_e.not46 = icmp eq i16 %ebits45, 0
  br i1 %has_e.not46, label %rprobe_next, label %rehash_put

rprobe_next:                                      ; preds = %rehash_item, %rprobe_next
  %pos48 = phi i64 [ %pos, %rprobe_next ], [ %pos41, %rehash_item ]
  %step47 = phi i64 [ %step_next, %rprobe_next ], [ 0, %rehash_item ]
  %step_next = add i64 %step47, 16
  %padd = add i64 %step_next, %pos48
  %pos = and i64 %padd, %new_mask
  %gp = getelementptr inbounds i8, ptr %new_ctrl59, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %ecmp = icmp eq <16 x i8> %grp, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits = bitcast <16 x i1> %ecmp to i16
  %has_e.not = icmp eq i16 %ebits, 0
  br i1 %has_e.not, label %rprobe_next, label %rehash_put

rehash_put:                                       ; preds = %rprobe_next, %rehash_item
  %pos.lcssa = phi i64 [ %pos41, %rehash_item ], [ %pos, %rprobe_next ]
  %ebits.lcssa = phi i16 [ %ebits45, %rehash_item ], [ %ebits, %rprobe_next ]
  %1 = tail call i16 @llvm.cttz.i16(i16 %ebits.lcssa, i1 true), !range !54
  %tz64 = zext nneg i16 %1 to i64
  %s_add = add i64 %pos.lcssa, %tz64
  %slot = and i64 %s_add, %new_mask
  %p.i = getelementptr inbounds i8, ptr %new_ctrl59, i64 %slot
  store i8 %h2, ptr %p.i, align 1
  %mir.i = icmp ult i64 %slot, 16
  br i1 %mir.i, label %do_mir.i, label %archx_dict_set_ctrl.exit

do_mir.i:                                         ; preds = %rehash_put
  %mp.i = getelementptr i8, ptr %0, i64 %slot
  store i8 %h2, ptr %mp.i, align 1
  br label %archx_dict_set_ctrl.exit

archx_dict_set_ctrl.exit:                         ; preds = %rehash_put, %do_mir.i
  %ip = getelementptr inbounds i32, ptr %idx_base65, i64 %slot
  %i32v = trunc i64 %i51 to i32
  store i32 %i32v, ptr %ip, align 4
  %i_next = add nuw nsw i64 %i51, 1
  %exitcond.not = icmp eq i64 %i_next, %len
  br i1 %exitcond.not, label %rehash_done, label %rehash_item

rehash_done:                                      ; preds = %archx_dict_set_ctrl.exit, %alloc_done.thread66, %alloc_done
  %new_vals63 = phi ptr [ %new_vals, %alloc_done ], [ %common.ret.op.i, %alloc_done.thread66 ], [ %new_vals64, %archx_dict_set_ctrl.exit ]
  %new_keys62 = phi ptr [ %new_keys, %alloc_done ], [ %common.ret.op.i16, %alloc_done.thread66 ], [ %new_keys61, %archx_dict_set_ctrl.exit ]
  %new_ctrl60 = phi ptr [ %new_ctrl, %alloc_done ], [ %common.ret.op.i36, %alloc_done.thread66 ], [ %new_ctrl59, %archx_dict_set_ctrl.exit ]
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 1
  store i64 %len, ptr %used_p, align 8
  store i64 %new_mask, ptr %mask_p, align 8
  store ptr %new_ctrl60, ptr %ctrl_p, align 8
  store ptr %new_keys62, ptr %keys_p, align 8
  store ptr %new_vals63, ptr %vals_p, align 8
  ret void
}

; Function Attrs: nounwind
define private fastcc i64 @archx_dict_upsert_i64(i64 %d, i64 %key) unnamed_addr #0 {
entry:
  %s1.i = lshr i64 %key, 30
  %x1.i = xor i64 %s1.i, %key
  %m1.i = mul i64 %x1.i, -4658895280553007687
  %s2.i = lshr i64 %m1.i, 27
  %x2.i = xor i64 %s2.i, %m1.i
  %m2.i = mul i64 %x2.i, -7723592293110705685
  %s3.i = lshr i64 %m2.i, 31
  %x3.i = xor i64 %s3.i, %m2.i
  %raw = and i64 %d, -4
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 4
  %ctrl0 = load ptr, ptr %ctrl_p, align 8
  %uninit = icmp eq ptr %ctrl0, null
  br i1 %uninit, label %probe_insert_init, label %chk_probe_existing

chk_probe_existing:                               ; preds = %entry
  %is_z.i = icmp eq i64 %raw, 0
  br i1 %is_z.i, label %archx_dict_find_h_i64.exit, label %do_probe.i

do_probe.i:                                       ; preds = %chk_probe_existing
  %mask_p.i = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 2
  %keys_p.i = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 5
  %mask.i = load i64, ptr %mask_p.i, align 8
  %keys.i = load ptr, ptr %keys_p.i, align 8
  %0 = getelementptr i8, ptr %ctrl0, i64 %mask.i
  %idx_base.i = getelementptr i8, ptr %0, i64 17
  %h2_64.i = lshr i64 %m2.i, 57
  %h2.i = trunc i64 %h2_64.i to i8
  %h2_ins.i = insertelement <16 x i8> poison, i8 %h2.i, i64 0
  %h2_vec.i = shufflevector <16 x i8> %h2_ins.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0.i = and i64 %mask.i, %x3.i
  br label %probe.i

probe.i:                                          ; preds = %next_grp.i, %do_probe.i
  %pos.i = phi i64 [ %pos0.i, %do_probe.i ], [ %pos_next.i, %next_grp.i ]
  %step.i = phi i64 [ 0, %do_probe.i ], [ %step_next.i, %next_grp.i ]
  %avail.i = phi i64 [ -1, %do_probe.i ], [ %avail_cur.i, %next_grp.i ]
  %gp.i = getelementptr inbounds i8, ptr %ctrl0, i64 %pos.i
  %grp.i = load <16 x i8>, ptr %gp.i, align 1
  %mcmp.i = icmp eq <16 x i8> %grp.i, %h2_vec.i
  %mbits.i = bitcast <16 x i1> %mcmp.i to i16
  %has_m.not.i3 = icmp eq i16 %mbits.i, 0
  br i1 %has_m.not.i3, label %chk_empty.i, label %chk_key.i.preheader

chk_key.i.preheader:                              ; preds = %probe.i
  %mmask0.i = zext i16 %mbits.i to i32
  br label %chk_key.i

chk_key.i:                                        ; preds = %chk_key.i.preheader, %mbit_cont.i
  %mmask.i4 = phi i32 [ %mmask_next.i, %mbit_cont.i ], [ %mmask0.i, %chk_key.i.preheader ]
  %tz.i = tail call i32 @llvm.cttz.i32(i32 %mmask.i4, i1 true), !range !53
  %tz64.i = zext nneg i32 %tz.i to i64
  %s_add.i = add i64 %pos.i, %tz64.i
  %slot.i = and i64 %s_add.i, %mask.i
  %ip.i = getelementptr inbounds i32, ptr %idx_base.i, i64 %slot.i
  %didx32.i = load i32, ptr %ip.i, align 4
  %didx.i = zext i32 %didx32.i to i64
  %kp.i = getelementptr inbounds i64, ptr %keys.i, i64 %didx.i
  %cand_k.i = load i64, ptr %kp.i, align 8
  %eq.i = icmp eq i64 %cand_k.i, %key
  br i1 %eq.i, label %found.i, label %mbit_cont.i

mbit_cont.i:                                      ; preds = %chk_key.i
  %mm1.i = add nsw i32 %mmask.i4, -1
  %mmask_next.i = and i32 %mm1.i, %mmask.i4
  %has_m.not.i = icmp eq i32 %mmask_next.i, 0
  br i1 %has_m.not.i, label %chk_empty.i, label %chk_key.i

chk_empty.i:                                      ; preds = %mbit_cont.i, %probe.i
  %need_a.i = icmp slt i64 %avail.i, 0
  br i1 %need_a.i, label %find_a.i, label %after_a.i

find_a.i:                                         ; preds = %chk_empty.i
  %acmp.i = icmp slt <16 x i8> %grp.i, zeroinitializer
  %abits16.i = bitcast <16 x i1> %acmp.i to i16
  %has_a0.not.i = icmp eq i16 %abits16.i, 0
  br i1 %has_a0.not.i, label %after_a.i, label %set_a.i

set_a.i:                                          ; preds = %find_a.i
  %1 = tail call i16 @llvm.cttz.i16(i16 %abits16.i, i1 true), !range !54
  %atz64.i = zext nneg i16 %1 to i64
  %as_add.i = add i64 %pos.i, %atz64.i
  %aslot.i = and i64 %as_add.i, %mask.i
  br label %after_a.i

after_a.i:                                        ; preds = %set_a.i, %find_a.i, %chk_empty.i
  %avail_cur.i = phi i64 [ %avail.i, %chk_empty.i ], [ -1, %find_a.i ], [ %aslot.i, %set_a.i ]
  %ecmp.i = icmp eq <16 x i8> %grp.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i = bitcast <16 x i1> %ecmp.i to i16
  %has_e.not.i = icmp eq i16 %ebits.i, 0
  br i1 %has_e.not.i, label %next_grp.i, label %not_found_avail.i

next_grp.i:                                       ; preds = %after_a.i
  %step_next.i = add i64 %step.i, 16
  %padd.i = add i64 %step_next.i, %pos.i
  %pos_next.i = and i64 %padd.i, %mask.i
  br label %probe.i

found.i:                                          ; preds = %chk_key.i
  %f0.i = insertvalue { i64, i64 } poison, i64 %didx.i, 0
  %f1.i = insertvalue { i64, i64 } %f0.i, i64 %slot.i, 1
  br label %archx_dict_find_h_i64.exit

not_found_avail.i:                                ; preds = %after_a.i
  %nf1.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i, 1
  br label %archx_dict_find_h_i64.exit

archx_dict_find_h_i64.exit:                       ; preds = %chk_probe_existing, %found.i, %not_found_avail.i
  %common.ret.op.i = phi { i64, i64 } [ %f1.i, %found.i ], [ %nf1.i, %not_found_avail.i ], [ { i64 -1, i64 -1 }, %chk_probe_existing ]
  %found_idx = extractvalue { i64, i64 } %common.ret.op.i, 0
  %avail_slot = extractvalue { i64, i64 } %common.ret.op.i, 1
  %exists = icmp sgt i64 %found_idx, -1
  br i1 %exists, label %common.ret, label %chk_cap

common.ret:                                       ; preds = %archx_dict_find_h_i64.exit, %archx_dict_set_ctrl.exit
  %found_idx.pn = phi i64 [ %d_idx, %archx_dict_set_ctrl.exit ], [ %found_idx, %archx_dict_find_h_i64.exit ]
  ret i64 %found_idx.pn

chk_cap:                                          ; preds = %archx_dict_find_h_i64.exit
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 1
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 2
  %used0 = load i64, ptr %used_p, align 8
  %mask0 = load i64, ptr %mask_p, align 8
  %scap0 = add i64 %mask0, 1
  %u1 = shl i64 %used0, 3
  %lhs = add i64 %u1, 8
  %rhs = mul i64 %scap0, 7
  %full = icmp sgt i64 %lhs, %rhs
  br i1 %full, label %probe_insert_init, label %fast_insert_prep

fast_insert_prep:                                 ; preds = %chk_cap
  %keys_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 5
  %keys_f = load ptr, ptr %keys_pf, align 8
  %2 = getelementptr i8, ptr %ctrl0, i64 %mask0
  br label %iput_commit

probe_insert_init:                                ; preds = %chk_cap, %entry
  tail call fastcc void @archx_dict_grow(ptr nonnull %hdr)
  %used_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 1
  %mask_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 2
  %keys_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 5
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %mask = load i64, ptr %mask_p2, align 8
  %keys = load ptr, ptr %keys_p2, align 8
  %scap = add i64 %mask, 1
  %3 = getelementptr i8, ptr %ctrl, i64 %mask
  %pos5 = and i64 %x3.i, %mask
  %gp6 = getelementptr inbounds i8, ptr %ctrl, i64 %pos5
  %grp7 = load <16 x i8>, ptr %gp6, align 1
  %avail_cmp8 = icmp slt <16 x i8> %grp7, zeroinitializer
  %abits9 = bitcast <16 x i1> %avail_cmp8 to i16
  %has_a.not10 = icmp eq i16 %abits9, 0
  br i1 %has_a.not10, label %inext, label %iput

inext:                                            ; preds = %probe_insert_init, %inext
  %pos12 = phi i64 [ %pos, %inext ], [ %pos5, %probe_insert_init ]
  %step11 = phi i64 [ %step_next, %inext ], [ 0, %probe_insert_init ]
  %step_next = add i64 %step11, 16
  %padd = add i64 %step_next, %pos12
  %pos = and i64 %padd, %mask
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %avail_cmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits = bitcast <16 x i1> %avail_cmp to i16
  %has_a.not = icmp eq i16 %abits, 0
  br i1 %has_a.not, label %inext, label %iput

iput:                                             ; preds = %inext, %probe_insert_init
  %pos.lcssa = phi i64 [ %pos5, %probe_insert_init ], [ %pos, %inext ]
  %abits.lcssa = phi i16 [ %abits9, %probe_insert_init ], [ %abits, %inext ]
  %4 = tail call i16 @llvm.cttz.i16(i16 %abits.lcssa, i1 true), !range !54
  %tz64 = zext nneg i16 %4 to i64
  %s_add = add i64 %pos.lcssa, %tz64
  %slot_g = and i64 %s_add, %mask
  %u_cur.pre = load i64, ptr %used_p2, align 8
  br label %iput_commit

iput_commit:                                      ; preds = %iput, %fast_insert_prep
  %u_cur = phi i64 [ %used0, %fast_insert_prep ], [ %u_cur.pre, %iput ]
  %slot = phi i64 [ %avail_slot, %fast_insert_prep ], [ %slot_g, %iput ]
  %ctrl_c = phi ptr [ %ctrl0, %fast_insert_prep ], [ %ctrl, %iput ]
  %scap_c = phi i64 [ %scap0, %fast_insert_prep ], [ %scap, %iput ]
  %.pn = phi ptr [ %2, %fast_insert_prep ], [ %3, %iput ]
  %keys_c = phi ptr [ %keys_f, %fast_insert_prep ], [ %keys, %iput ]
  %used_pc = phi ptr [ %used_p, %fast_insert_prep ], [ %used_p2, %iput ]
  %h2_c.in = lshr i64 %m2.i, 57
  %h2_c = trunc i64 %h2_c.in to i8
  %idx_base_c = getelementptr i8, ptr %.pn, i64 17
  %sp_c = getelementptr inbounds i8, ptr %ctrl_c, i64 %slot
  %old_cb = load i8, ptr %sp_c, align 1
  %was_empty = icmp eq i8 %old_cb, -128
  %u_inc = zext i1 %was_empty to i64
  %u_new = add i64 %u_cur, %u_inc
  store i64 %u_new, ptr %used_pc, align 8
  store i8 %h2_c, ptr %sp_c, align 1
  %mir.i = icmp ult i64 %slot, 16
  br i1 %mir.i, label %do_mir.i, label %archx_dict_set_ctrl.exit

do_mir.i:                                         ; preds = %iput_commit
  %5 = getelementptr i8, ptr %ctrl_c, i64 %scap_c
  %mp.i = getelementptr i8, ptr %5, i64 %slot
  store i8 %h2_c, ptr %mp.i, align 1
  br label %archx_dict_set_ctrl.exit

archx_dict_set_ctrl.exit:                         ; preds = %iput_commit, %do_mir.i
  %d_idx = load i64, ptr %hdr, align 8
  %d_new = add i64 %d_idx, 1
  store i64 %d_new, ptr %hdr, align 8
  %ip = getelementptr inbounds i32, ptr %idx_base_c, i64 %slot
  %d_idx32 = trunc i64 %d_idx to i32
  store i32 %d_idx32, ptr %ip, align 4
  %kp = getelementptr inbounds i64, ptr %keys_c, i64 %d_idx
  store i64 %key, ptr %kp, align 8
  br label %common.ret
}

; Function Attrs: nounwind
define private fastcc i64 @archx_dict_upsert_str(i64 %d, %ArchxStr %key) unnamed_addr #0 {
entry:
  %w0.i = extractvalue %ArchxStr %key, 0
  %w1.i = extractvalue %ArchxStr %key, 1
  %len.i = and i64 %w0.i, 4294967295
  %short.i = icmp ult i64 %len.i, 13
  br i1 %short.i, label %sso_hash.i, label %l_body.i.preheader

sso_hash.i:                                       ; preds = %entry
  %p0_raw.i = lshr i64 %w0.i, 32
  %le4.i = icmp ult i64 %len.i, 5
  br i1 %le4.i, label %sso_le4.i, label %sso_gt4.i

sso_le4.i:                                        ; preds = %sso_hash.i
  %sh0.i = shl nuw nsw i64 %len.i, 3
  %notmask1.i = shl nsw i64 -1, %sh0.i
  %m0.i = xor i64 %notmask1.i, -1
  %p0_4.i = and i64 %p0_raw.i, %m0.i
  br label %sso_mix.i

sso_gt4.i:                                        ; preds = %sso_hash.i
  %eq12.i = icmp eq i64 %len.i, 12
  br i1 %eq12.i, label %sso_mix.i, label %sso_mid.i

sso_mid.i:                                        ; preds = %sso_gt4.i
  %rem.i = shl nuw nsw i64 %len.i, 3
  %sh1.i = add nsw i64 %rem.i, -32
  %notmask.i = shl nsw i64 -1, %sh1.i
  %m1.i = xor i64 %notmask.i, -1
  %p1_m.i = and i64 %w1.i, %m1.i
  br label %sso_mix.i

sso_mix.i:                                        ; preds = %sso_mid.i, %sso_gt4.i, %sso_le4.i
  %p0.i = phi i64 [ %p0_4.i, %sso_le4.i ], [ %p0_raw.i, %sso_mid.i ], [ %p0_raw.i, %sso_gt4.i ]
  %p1.i = phi i64 [ 0, %sso_le4.i ], [ %p1_m.i, %sso_mid.i ], [ %w1.i, %sso_gt4.i ]
  %a0.i = mul i64 %p0.i, -7046029254386353131
  %a1.i = mul i64 %p1.i, -4417276706812531889
  %ax.i = xor i64 %a1.i, %a0.i
  %s1.i10.i = lshr i64 %ax.i, 30
  %0 = xor i64 %len.i, %s1.i10.i
  %x1.i11.i = xor i64 %0, %ax.i
  br label %archx_hash_str.exit

l_body.i.preheader:                               ; preds = %entry
  %raw.i = and i64 %w1.i, -4
  %ptr.i = inttoptr i64 %raw.i to ptr
  %seed.i = mul i64 %len.i, -7046029254386353131
  %1 = add nsw i64 %len.i, -8
  %2 = icmp ult i64 %1, 8
  br i1 %2, label %l_tail_cond.i.preheader.unr-lcssa, label %l_body.i.preheader.new

l_body.i.preheader.new:                           ; preds = %l_body.i.preheader
  %3 = lshr i64 %1, 3
  %4 = add nuw nsw i64 %3, 1
  %unroll_iter = and i64 %4, 4611686018427387902
  br label %l_body.i

l_tail_cond.i.preheader.unr-lcssa:                ; preds = %l_body.i, %l_body.i.preheader
  %acc_next.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader ], [ %acc_next.i.1, %l_body.i ]
  %idx_next.i.lcssa.ph = phi i64 [ undef, %l_body.i.preheader ], [ %idx_next.i.1, %l_body.i ]
  %acc.i17.unr = phi i64 [ %seed.i, %l_body.i.preheader ], [ %acc_next.i.1, %l_body.i ]
  %idx.i16.unr = phi i64 [ 0, %l_body.i.preheader ], [ %idx_next.i.1, %l_body.i ]
  %5 = and i64 %1, 8
  %lcmp.mod.not.not = icmp eq i64 %5, 0
  br i1 %lcmp.mod.not.not, label %l_body.i.epil, label %l_tail_cond.i.preheader

l_body.i.epil:                                    ; preds = %l_tail_cond.i.preheader.unr-lcssa
  %lp.i.epil = getelementptr inbounds i8, ptr %ptr.i, i64 %idx.i16.unr
  %lane.i.epil = load i64, ptr %lp.i.epil, align 4
  %lm.i.epil = mul i64 %lane.i.epil, -4417276706812531889
  %lx.i.epil = xor i64 %lm.i.epil, %acc.i17.unr
  %s1.i2.i.epil = lshr i64 %lx.i.epil, 30
  %x1.i3.i.epil = xor i64 %s1.i2.i.epil, %lx.i.epil
  %m1.i4.i.epil = mul i64 %x1.i3.i.epil, -4658895280553007687
  %s2.i5.i.epil = lshr i64 %m1.i4.i.epil, 27
  %x2.i6.i.epil = xor i64 %s2.i5.i.epil, %m1.i4.i.epil
  %m2.i7.i.epil = mul i64 %x2.i6.i.epil, -7723592293110705685
  %s3.i8.i.epil = lshr i64 %m2.i7.i.epil, 31
  %x3.i9.i.epil = xor i64 %s3.i8.i.epil, %m2.i7.i.epil
  %acc_next.i.epil = add i64 %x3.i9.i.epil, %idx.i16.unr
  %idx_next.i.epil = add nuw nsw i64 %idx.i16.unr, 8
  br label %l_tail_cond.i.preheader

l_tail_cond.i.preheader:                          ; preds = %l_tail_cond.i.preheader.unr-lcssa, %l_body.i.epil
  %acc_next.i.lcssa = phi i64 [ %acc_next.i.lcssa.ph, %l_tail_cond.i.preheader.unr-lcssa ], [ %acc_next.i.epil, %l_body.i.epil ]
  %idx_next.i.lcssa = phi i64 [ %idx_next.i.lcssa.ph, %l_tail_cond.i.preheader.unr-lcssa ], [ %idx_next.i.epil, %l_body.i.epil ]
  %tmore.i19 = icmp ult i64 %idx_next.i.lcssa, %len.i
  br i1 %tmore.i19, label %l_tail_body.i.preheader, label %l_done.i

l_tail_body.i.preheader:                          ; preds = %l_tail_cond.i.preheader
  %6 = sub i64 %w0.i, %idx_next.i.lcssa
  %xtraiter11 = and i64 %6, 3
  %lcmp.mod12.not = icmp eq i64 %xtraiter11, 0
  br i1 %lcmp.mod12.not, label %l_tail_body.i.prol.loopexit, label %l_tail_body.i.prol

l_tail_body.i.prol:                               ; preds = %l_tail_body.i.preheader, %l_tail_body.i.prol
  %tacc.i21.prol = phi i64 [ %tacc_next.i.prol, %l_tail_body.i.prol ], [ %acc_next.i.lcssa, %l_tail_body.i.preheader ]
  %ti.i20.prol = phi i64 [ %ti_next.i.prol, %l_tail_body.i.prol ], [ %idx_next.i.lcssa, %l_tail_body.i.preheader ]
  %prol.iter = phi i64 [ %prol.iter.next, %l_tail_body.i.prol ], [ 0, %l_tail_body.i.preheader ]
  %tp.i.prol = getelementptr inbounds i8, ptr %ptr.i, i64 %ti.i20.prol
  %tb.i.prol = load i8, ptr %tp.i.prol, align 1
  %tz.i.prol = zext i8 %tb.i.prol to i64
  %tx.i.prol = xor i64 %tacc.i21.prol, %tz.i.prol
  %tacc_next.i.prol = mul i64 %tx.i.prol, 1099511628211
  %ti_next.i.prol = add nuw nsw i64 %ti.i20.prol, 1
  %prol.iter.next = add i64 %prol.iter, 1
  %prol.iter.cmp.not = icmp eq i64 %prol.iter.next, %xtraiter11
  br i1 %prol.iter.cmp.not, label %l_tail_body.i.prol.loopexit, label %l_tail_body.i.prol, !llvm.loop !57

l_tail_body.i.prol.loopexit:                      ; preds = %l_tail_body.i.prol, %l_tail_body.i.preheader
  %tacc_next.i.lcssa.unr = phi i64 [ undef, %l_tail_body.i.preheader ], [ %tacc_next.i.prol, %l_tail_body.i.prol ]
  %tacc.i21.unr = phi i64 [ %acc_next.i.lcssa, %l_tail_body.i.preheader ], [ %tacc_next.i.prol, %l_tail_body.i.prol ]
  %ti.i20.unr = phi i64 [ %idx_next.i.lcssa, %l_tail_body.i.preheader ], [ %ti_next.i.prol, %l_tail_body.i.prol ]
  %7 = sub i64 %idx_next.i.lcssa, %len.i
  %8 = icmp ugt i64 %7, -4
  br i1 %8, label %l_done.i, label %l_tail_body.i.preheader.new

l_tail_body.i.preheader.new:                      ; preds = %l_tail_body.i.prol.loopexit
  %invariant.gep = getelementptr i8, ptr %ptr.i, i64 1
  %invariant.gep17 = getelementptr i8, ptr %ptr.i, i64 2
  %invariant.gep19 = getelementptr i8, ptr %ptr.i, i64 3
  br label %l_tail_body.i

l_body.i:                                         ; preds = %l_body.i, %l_body.i.preheader.new
  %acc.i17 = phi i64 [ %seed.i, %l_body.i.preheader.new ], [ %acc_next.i.1, %l_body.i ]
  %idx.i16 = phi i64 [ 0, %l_body.i.preheader.new ], [ %idx_next.i.1, %l_body.i ]
  %niter = phi i64 [ 0, %l_body.i.preheader.new ], [ %niter.next.1, %l_body.i ]
  %lp.i = getelementptr inbounds i8, ptr %ptr.i, i64 %idx.i16
  %lane.i = load i64, ptr %lp.i, align 4
  %lm.i = mul i64 %lane.i, -4417276706812531889
  %lx.i = xor i64 %lm.i, %acc.i17
  %s1.i2.i = lshr i64 %lx.i, 30
  %x1.i3.i = xor i64 %s1.i2.i, %lx.i
  %m1.i4.i = mul i64 %x1.i3.i, -4658895280553007687
  %s2.i5.i = lshr i64 %m1.i4.i, 27
  %x2.i6.i = xor i64 %s2.i5.i, %m1.i4.i
  %m2.i7.i = mul i64 %x2.i6.i, -7723592293110705685
  %s3.i8.i = lshr i64 %m2.i7.i, 31
  %x3.i9.i = xor i64 %s3.i8.i, %m2.i7.i
  %acc_next.i = add i64 %x3.i9.i, %idx.i16
  %idx_next.i = or disjoint i64 %idx.i16, 8
  %lp.i.1 = getelementptr inbounds i8, ptr %ptr.i, i64 %idx_next.i
  %lane.i.1 = load i64, ptr %lp.i.1, align 4
  %lm.i.1 = mul i64 %lane.i.1, -4417276706812531889
  %lx.i.1 = xor i64 %lm.i.1, %acc_next.i
  %s1.i2.i.1 = lshr i64 %lx.i.1, 30
  %x1.i3.i.1 = xor i64 %s1.i2.i.1, %lx.i.1
  %m1.i4.i.1 = mul i64 %x1.i3.i.1, -4658895280553007687
  %s2.i5.i.1 = lshr i64 %m1.i4.i.1, 27
  %x2.i6.i.1 = xor i64 %s2.i5.i.1, %m1.i4.i.1
  %m2.i7.i.1 = mul i64 %x2.i6.i.1, -7723592293110705685
  %s3.i8.i.1 = lshr i64 %m2.i7.i.1, 31
  %x3.i9.i.1 = xor i64 %s3.i8.i.1, %m2.i7.i.1
  %acc_next.i.1 = add i64 %x3.i9.i.1, %idx_next.i
  %idx_next.i.1 = add nuw nsw i64 %idx.i16, 16
  %niter.next.1 = add i64 %niter, 2
  %niter.ncmp.1.not = icmp eq i64 %niter.next.1, %unroll_iter
  br i1 %niter.ncmp.1.not, label %l_tail_cond.i.preheader.unr-lcssa, label %l_body.i

l_tail_body.i:                                    ; preds = %l_tail_body.i, %l_tail_body.i.preheader.new
  %tacc.i21 = phi i64 [ %tacc.i21.unr, %l_tail_body.i.preheader.new ], [ %tacc_next.i.3, %l_tail_body.i ]
  %ti.i20 = phi i64 [ %ti.i20.unr, %l_tail_body.i.preheader.new ], [ %ti_next.i.3, %l_tail_body.i ]
  %tp.i = getelementptr inbounds i8, ptr %ptr.i, i64 %ti.i20
  %tb.i = load i8, ptr %tp.i, align 1
  %tz.i = zext i8 %tb.i to i64
  %tx.i = xor i64 %tacc.i21, %tz.i
  %tacc_next.i = mul i64 %tx.i, 1099511628211
  %gep = getelementptr i8, ptr %invariant.gep, i64 %ti.i20
  %tb.i.1 = load i8, ptr %gep, align 1
  %tz.i.1 = zext i8 %tb.i.1 to i64
  %tx.i.1 = xor i64 %tacc_next.i, %tz.i.1
  %tacc_next.i.1 = mul i64 %tx.i.1, 1099511628211
  %gep18 = getelementptr i8, ptr %invariant.gep17, i64 %ti.i20
  %tb.i.2 = load i8, ptr %gep18, align 1
  %tz.i.2 = zext i8 %tb.i.2 to i64
  %tx.i.2 = xor i64 %tacc_next.i.1, %tz.i.2
  %tacc_next.i.2 = mul i64 %tx.i.2, 1099511628211
  %gep20 = getelementptr i8, ptr %invariant.gep19, i64 %ti.i20
  %tb.i.3 = load i8, ptr %gep20, align 1
  %tz.i.3 = zext i8 %tb.i.3 to i64
  %tx.i.3 = xor i64 %tacc_next.i.2, %tz.i.3
  %tacc_next.i.3 = mul i64 %tx.i.3, 1099511628211
  %ti_next.i.3 = add nuw nsw i64 %ti.i20, 4
  %exitcond.not.3 = icmp eq i64 %ti_next.i.3, %len.i
  br i1 %exitcond.not.3, label %l_done.i, label %l_tail_body.i

l_done.i:                                         ; preds = %l_tail_body.i.prol.loopexit, %l_tail_body.i, %l_tail_cond.i.preheader
  %tacc.i.lcssa = phi i64 [ %acc_next.i.lcssa, %l_tail_cond.i.preheader ], [ %tacc_next.i.lcssa.unr, %l_tail_body.i.prol.loopexit ], [ %tacc_next.i.3, %l_tail_body.i ]
  %s1.i.i = lshr i64 %tacc.i.lcssa, 30
  %x1.i.i = xor i64 %s1.i.i, %tacc.i.lcssa
  br label %archx_hash_str.exit

archx_hash_str.exit:                              ; preds = %sso_mix.i, %l_done.i
  %x1.i11.i.sink = phi i64 [ %x1.i11.i, %sso_mix.i ], [ %x1.i.i, %l_done.i ]
  %m1.i12.i = mul i64 %x1.i11.i.sink, -4658895280553007687
  %s2.i13.i = lshr i64 %m1.i12.i, 27
  %x2.i14.i = xor i64 %s2.i13.i, %m1.i12.i
  %m2.i15.i = mul i64 %x2.i14.i, -7723592293110705685
  %s3.i16.i = lshr i64 %m2.i15.i, 31
  %x3.i17.i = xor i64 %s3.i16.i, %m2.i15.i
  %raw = and i64 %d, -4
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 4
  %ctrl0 = load ptr, ptr %ctrl_p, align 8
  %uninit = icmp eq ptr %ctrl0, null
  br i1 %uninit, label %probe_insert_init, label %chk_probe_existing

chk_probe_existing:                               ; preds = %archx_hash_str.exit
  %is_z.i = icmp eq i64 %raw, 0
  br i1 %is_z.i, label %archx_dict_find_h_str.exit, label %do_probe.i

do_probe.i:                                       ; preds = %chk_probe_existing
  %mask_p.i = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 2
  %keys_p.i = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 5
  %mask.i = load i64, ptr %mask_p.i, align 8
  %keys.i = load ptr, ptr %keys_p.i, align 8
  %9 = getelementptr i8, ptr %ctrl0, i64 %mask.i
  %idx_base.i = getelementptr i8, ptr %9, i64 17
  %h2_64.i = lshr i64 %m2.i15.i, 57
  %h2.i = trunc i64 %h2_64.i to i8
  %h2_ins.i = insertelement <16 x i8> poison, i8 %h2.i, i64 0
  %h2_vec.i = shufflevector <16 x i8> %h2_ins.i, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0.i = and i64 %mask.i, %x3.i17.i
  %bp_i.i.i = and i64 %w1.i, -4
  %bp.i.i = inttoptr i64 %bp_i.i.i to ptr
  %bp4.i.i = getelementptr inbounds i8, ptr %bp.i.i, i64 4
  %rem.i.i = add nsw i64 %len.i, -4
  br label %probe.i

probe.i:                                          ; preds = %next_grp.i, %do_probe.i
  %pos.i = phi i64 [ %pos0.i, %do_probe.i ], [ %pos_next.i, %next_grp.i ]
  %step.i = phi i64 [ 0, %do_probe.i ], [ %step_next.i, %next_grp.i ]
  %avail.i = phi i64 [ -1, %do_probe.i ], [ %avail_cur.i, %next_grp.i ]
  %gp.i = getelementptr inbounds i8, ptr %ctrl0, i64 %pos.i
  %grp.i = load <16 x i8>, ptr %gp.i, align 1
  %mcmp.i = icmp eq <16 x i8> %grp.i, %h2_vec.i
  %mbits.i = bitcast <16 x i1> %mcmp.i to i16
  %has_m.not.i23 = icmp eq i16 %mbits.i, 0
  br i1 %has_m.not.i23, label %chk_empty.i, label %chk_key.i.preheader

chk_key.i.preheader:                              ; preds = %probe.i
  %mmask0.i = zext i16 %mbits.i to i32
  br label %chk_key.i

chk_key.i:                                        ; preds = %chk_key.i.preheader, %mbit_cont.i
  %mmask.i24 = phi i32 [ %mmask_next.i, %mbit_cont.i ], [ %mmask0.i, %chk_key.i.preheader ]
  %tz.i6 = tail call i32 @llvm.cttz.i32(i32 %mmask.i24, i1 true), !range !53
  %tz64.i = zext nneg i32 %tz.i6 to i64
  %s_add.i = add i64 %pos.i, %tz64.i
  %slot.i = and i64 %s_add.i, %mask.i
  %ip.i = getelementptr inbounds i32, ptr %idx_base.i, i64 %slot.i
  %didx32.i = load i32, ptr %ip.i, align 4
  %didx.i = zext i32 %didx32.i to i64
  %kp.i = getelementptr inbounds %ArchxStr, ptr %keys.i, i64 %didx.i
  %cand_k.unpack.i = load i64, ptr %kp.i, align 8
  %cand_k.elt1.i = getelementptr inbounds %ArchxStr, ptr %keys.i, i64 %didx.i, i32 1
  %cand_k.unpack2.i = load i64, ptr %cand_k.elt1.i, align 8
  %w0_eq.i.i = icmp eq i64 %cand_k.unpack.i, %w0.i
  br i1 %w0_eq.i.i, label %chk_len.i.i, label %mbit_cont.i

chk_len.i.i:                                      ; preds = %chk_key.i
  br i1 %short.i, label %cmp_short.i.i, label %cmp_long.i.i

cmp_short.i.i:                                    ; preds = %chk_len.i.i
  %eq_s.i.i = icmp eq i64 %cand_k.unpack2.i, %w1.i
  br i1 %eq_s.i.i, label %found.i, label %mbit_cont.i

cmp_long.i.i:                                     ; preds = %chk_len.i.i
  %ap_i.i.i = and i64 %cand_k.unpack2.i, -4
  %same_ptr.i.i = icmp eq i64 %ap_i.i.i, %bp_i.i.i
  br i1 %same_ptr.i.i, label %found.i, label %archx_str_eq.exit.i

archx_str_eq.exit.i:                              ; preds = %cmp_long.i.i
  %ap.i.i = inttoptr i64 %ap_i.i.i to ptr
  %ap4.i.i = getelementptr inbounds i8, ptr %ap.i.i, i64 4
  %bcmp.i.i = tail call i32 @bcmp(ptr nonnull %ap4.i.i, ptr nonnull %bp4.i.i, i64 %rem.i.i)
  %eq_m.i.i = icmp eq i32 %bcmp.i.i, 0
  br i1 %eq_m.i.i, label %found.i, label %mbit_cont.i

mbit_cont.i:                                      ; preds = %chk_key.i, %cmp_short.i.i, %archx_str_eq.exit.i
  %mm1.i = add nsw i32 %mmask.i24, -1
  %mmask_next.i = and i32 %mm1.i, %mmask.i24
  %has_m.not.i = icmp eq i32 %mmask_next.i, 0
  br i1 %has_m.not.i, label %chk_empty.i, label %chk_key.i

chk_empty.i:                                      ; preds = %mbit_cont.i, %probe.i
  %need_a.i = icmp slt i64 %avail.i, 0
  br i1 %need_a.i, label %find_a.i, label %after_a.i

find_a.i:                                         ; preds = %chk_empty.i
  %acmp.i = icmp slt <16 x i8> %grp.i, zeroinitializer
  %abits16.i = bitcast <16 x i1> %acmp.i to i16
  %has_a0.not.i = icmp eq i16 %abits16.i, 0
  br i1 %has_a0.not.i, label %after_a.i, label %set_a.i

set_a.i:                                          ; preds = %find_a.i
  %10 = tail call i16 @llvm.cttz.i16(i16 %abits16.i, i1 true), !range !54
  %atz64.i = zext nneg i16 %10 to i64
  %as_add.i = add i64 %pos.i, %atz64.i
  %aslot.i = and i64 %as_add.i, %mask.i
  br label %after_a.i

after_a.i:                                        ; preds = %set_a.i, %find_a.i, %chk_empty.i
  %avail_cur.i = phi i64 [ %avail.i, %chk_empty.i ], [ -1, %find_a.i ], [ %aslot.i, %set_a.i ]
  %ecmp.i = icmp eq <16 x i8> %grp.i, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits.i = bitcast <16 x i1> %ecmp.i to i16
  %has_e.not.i = icmp eq i16 %ebits.i, 0
  br i1 %has_e.not.i, label %next_grp.i, label %not_found_avail.i

next_grp.i:                                       ; preds = %after_a.i
  %step_next.i = add i64 %step.i, 16
  %padd.i = add i64 %step_next.i, %pos.i
  %pos_next.i = and i64 %padd.i, %mask.i
  br label %probe.i

found.i:                                          ; preds = %cmp_long.i.i, %cmp_short.i.i, %archx_str_eq.exit.i
  %f0.i = insertvalue { i64, i64 } poison, i64 %didx.i, 0
  %f1.i = insertvalue { i64, i64 } %f0.i, i64 %slot.i, 1
  br label %archx_dict_find_h_str.exit

not_found_avail.i:                                ; preds = %after_a.i
  %nf1.i = insertvalue { i64, i64 } { i64 -1, i64 poison }, i64 %avail_cur.i, 1
  br label %archx_dict_find_h_str.exit

archx_dict_find_h_str.exit:                       ; preds = %chk_probe_existing, %found.i, %not_found_avail.i
  %common.ret.op.i7 = phi { i64, i64 } [ %f1.i, %found.i ], [ %nf1.i, %not_found_avail.i ], [ { i64 -1, i64 -1 }, %chk_probe_existing ]
  %found_idx = extractvalue { i64, i64 } %common.ret.op.i7, 0
  %avail_slot = extractvalue { i64, i64 } %common.ret.op.i7, 1
  %exists = icmp sgt i64 %found_idx, -1
  br i1 %exists, label %common.ret, label %chk_cap

common.ret:                                       ; preds = %archx_dict_find_h_str.exit, %archx_str_clone.exit
  %found_idx.pn = phi i64 [ %d_idx, %archx_str_clone.exit ], [ %found_idx, %archx_dict_find_h_str.exit ]
  ret i64 %found_idx.pn

chk_cap:                                          ; preds = %archx_dict_find_h_str.exit
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 1
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 2
  %used0 = load i64, ptr %used_p, align 8
  %mask0 = load i64, ptr %mask_p, align 8
  %scap0 = add i64 %mask0, 1
  %u1 = shl i64 %used0, 3
  %lhs = add i64 %u1, 8
  %rhs = mul i64 %scap0, 7
  %full = icmp sgt i64 %lhs, %rhs
  br i1 %full, label %probe_insert_init, label %fast_insert_prep

fast_insert_prep:                                 ; preds = %chk_cap
  %keys_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 5
  %keys_f = load ptr, ptr %keys_pf, align 8
  %11 = getelementptr i8, ptr %ctrl0, i64 %mask0
  br label %iput_commit

probe_insert_init:                                ; preds = %chk_cap, %archx_hash_str.exit
  tail call fastcc void @archx_dict_grow(ptr nonnull %hdr)
  %used_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 1
  %mask_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 2
  %keys_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i64 0, i32 5
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %mask = load i64, ptr %mask_p2, align 8
  %keys = load ptr, ptr %keys_p2, align 8
  %scap = add i64 %mask, 1
  %12 = getelementptr i8, ptr %ctrl, i64 %mask
  %pos25 = and i64 %x3.i17.i, %mask
  %gp26 = getelementptr inbounds i8, ptr %ctrl, i64 %pos25
  %grp27 = load <16 x i8>, ptr %gp26, align 1
  %avail_cmp28 = icmp slt <16 x i8> %grp27, zeroinitializer
  %abits29 = bitcast <16 x i1> %avail_cmp28 to i16
  %has_a.not30 = icmp eq i16 %abits29, 0
  br i1 %has_a.not30, label %inext, label %iput

inext:                                            ; preds = %probe_insert_init, %inext
  %pos32 = phi i64 [ %pos, %inext ], [ %pos25, %probe_insert_init ]
  %step31 = phi i64 [ %step_next, %inext ], [ 0, %probe_insert_init ]
  %step_next = add i64 %step31, 16
  %padd = add i64 %step_next, %pos32
  %pos = and i64 %padd, %mask
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %avail_cmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits = bitcast <16 x i1> %avail_cmp to i16
  %has_a.not = icmp eq i16 %abits, 0
  br i1 %has_a.not, label %inext, label %iput

iput:                                             ; preds = %inext, %probe_insert_init
  %pos.lcssa = phi i64 [ %pos25, %probe_insert_init ], [ %pos, %inext ]
  %abits.lcssa = phi i16 [ %abits29, %probe_insert_init ], [ %abits, %inext ]
  %13 = tail call i16 @llvm.cttz.i16(i16 %abits.lcssa, i1 true), !range !54
  %tz64 = zext nneg i16 %13 to i64
  %s_add = add i64 %pos.lcssa, %tz64
  %slot_g = and i64 %s_add, %mask
  %u_cur.pre = load i64, ptr %used_p2, align 8
  br label %iput_commit

iput_commit:                                      ; preds = %iput, %fast_insert_prep
  %u_cur = phi i64 [ %used0, %fast_insert_prep ], [ %u_cur.pre, %iput ]
  %slot = phi i64 [ %avail_slot, %fast_insert_prep ], [ %slot_g, %iput ]
  %ctrl_c = phi ptr [ %ctrl0, %fast_insert_prep ], [ %ctrl, %iput ]
  %scap_c = phi i64 [ %scap0, %fast_insert_prep ], [ %scap, %iput ]
  %.pn = phi ptr [ %11, %fast_insert_prep ], [ %12, %iput ]
  %keys_c = phi ptr [ %keys_f, %fast_insert_prep ], [ %keys, %iput ]
  %used_pc = phi ptr [ %used_p, %fast_insert_prep ], [ %used_p2, %iput ]
  %h2_c.in = lshr i64 %m2.i15.i, 57
  %h2_c = trunc i64 %h2_c.in to i8
  %idx_base_c = getelementptr i8, ptr %.pn, i64 17
  %sp_c = getelementptr inbounds i8, ptr %ctrl_c, i64 %slot
  %old_cb = load i8, ptr %sp_c, align 1
  %was_empty = icmp eq i8 %old_cb, -128
  %u_inc = zext i1 %was_empty to i64
  %u_new = add i64 %u_cur, %u_inc
  store i64 %u_new, ptr %used_pc, align 8
  store i8 %h2_c, ptr %sp_c, align 1
  %mir.i = icmp ult i64 %slot, 16
  br i1 %mir.i, label %do_mir.i, label %archx_dict_set_ctrl.exit

do_mir.i:                                         ; preds = %iput_commit
  %14 = getelementptr i8, ptr %ctrl_c, i64 %scap_c
  %mp.i = getelementptr i8, ptr %14, i64 %slot
  store i8 %h2_c, ptr %mp.i, align 1
  br label %archx_dict_set_ctrl.exit

archx_dict_set_ctrl.exit:                         ; preds = %iput_commit, %do_mir.i
  %d_idx = load i64, ptr %hdr, align 8
  %d_new = add i64 %d_idx, 1
  store i64 %d_new, ptr %hdr, align 8
  %ip = getelementptr inbounds i32, ptr %idx_base_c, i64 %slot
  %d_idx32 = trunc i64 %d_idx to i32
  store i32 %d_idx32, ptr %ip, align 4
  %tag.i = and i64 %w1.i, 3
  %owned.not.i = icmp eq i64 %tag.i, 0
  %or.cond = select i1 %short.i, i1 true, i1 %owned.not.i
  br i1 %or.cond, label %archx_str_clone.exit, label %dup_heap.i

dup_heap.i:                                       ; preds = %archx_dict_set_ctrl.exit
  %dst.i = tail call noalias align 16 ptr @malloc(i64 %len.i)
  %isnull.i = icmp eq ptr %dst.i, null
  br i1 %isnull.i, label %oom.i, label %copy.i

oom.i:                                            ; preds = %dup_heap.i
  tail call fastcc void @archx_oom_fail()
  unreachable

copy.i:                                           ; preds = %dup_heap.i
  %src_i.i = and i64 %w1.i, -4
  %src.i = inttoptr i64 %src_i.i to ptr
  tail call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst.i, ptr nonnull align 4 %src.i, i64 %len.i, i1 false)
  %dst_i.i = ptrtoint ptr %dst.i to i64
  %tagged.i = or disjoint i64 %dst_i.i, 1
  %.pre = extractvalue %ArchxStr %key, 0
  br label %archx_str_clone.exit

archx_str_clone.exit:                             ; preds = %archx_dict_set_ctrl.exit, %copy.i
  %stored_k.elt2.pre-phi = phi i64 [ %w1.i, %archx_dict_set_ctrl.exit ], [ %tagged.i, %copy.i ]
  %stored_k.elt.pre-phi = phi i64 [ %w0.i, %archx_dict_set_ctrl.exit ], [ %.pre, %copy.i ]
  %kp = getelementptr inbounds %ArchxStr, ptr %keys_c, i64 %d_idx
  store i64 %stored_k.elt.pre-phi, ptr %kp, align 8
  %kp.repack1 = getelementptr inbounds %ArchxStr, ptr %keys_c, i64 %d_idx, i32 1
  store i64 %stored_k.elt2.pre-phi, ptr %kp.repack1, align 8
  br label %common.ret
}

; Function Attrs: cold noreturn nounwind
define private fastcc void @archx_key_fail() unnamed_addr #2 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.2)
  tail call void @exit(i32 101)
  unreachable
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.cttz.i32(i32, i1 immarg) #10

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.abs.i64(i64, i1 immarg) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smin.i64(i64, i64) #12

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.umax.i64(i64, i64) #12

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
attributes #11 = { nofree norecurse nosync nounwind memory(read, inaccessiblemem: none) }
attributes #12 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #13 = { nofree nounwind willreturn memory(argmem: read) }
attributes #14 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40, !41, !42, !43, !44, !45, !46, !47, !48, !49, !50}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"bounds:vocab[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"13", !"detail", !"for-loop induction variable `i` is bounded by `len(vocab)`; the array length does not change in the loop body"}
!5 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"%t30", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"12", !"detail", !"for-loop step: induction variable `i` is guarded by `i < end` with step 1, so i + 1 <= end <= i64::MAX; step counter increments are non-negative"}
!6 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"%t52", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"12", !"detail", !"for-loop slow-path step: induction variable `i` is guarded by `i < end` with step 1; i + 1 fits i64"}
!7 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"%t58", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"15", !"detail", !"*: [0, 8191] * [73, 73] => [0, 597943] fits i64"}
!8 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"%t121", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"14", !"detail", !"for-loop step for `step`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!9 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"%t127", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"19", !"detail", !"*: [0, 2047] * [131, 131] => [0, 268157] fits i64"}
!10 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"%t175", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"18", !"detail", !"for-loop step for `p`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!11 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"%t217", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"24", !"detail", !"container iteration index is guarded by `index < len` with len <= MAX_ARRAY_LEN (2^47); index + 1 is non-negative and fits i64"}
!12 = !{!"function", !"archx_fn_10_dict_bench_13_run_str_bench", !"value", !"%t220", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"9", !"detail", !"for-loop step for `r`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!13 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t7", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"31", !"detail", !"*: [0, 32767] * [17, 17] => [0, 557039] fits i64"}
!14 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t13", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"32", !"detail", !"*: [0, 32767] * [31, 31] => [0, 1015777] fits i64"}
!15 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t39", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"30", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!16 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t46", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"35", !"detail", !"*: [0, 32767] * [17, 17] => [0, 557039] fits i64"}
!17 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t68", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"34", !"detail", !"for-loop step for `i`: positive constant step 4 with i < end and bounded end keeps i + step within i64"}
!18 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t74", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"38", !"detail", !"*: [0, 8191] * [13, 13] => [0, 106483] fits i64"}
!19 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t80", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"39", !"detail", !"*: [0, 8191] * [5, 5] => [0, 40955] fits i64"}
!20 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t93", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"37", !"detail", !"for-loop step for `j`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!21 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t149", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"43", !"detail", !"container iteration index is guarded by `index < len` with len <= MAX_ARRAY_LEN (2^47); index + 1 is non-negative and fits i64"}
!22 = !{!"function", !"archx_fn_10_dict_bench_13_run_int_bench", !"value", !"%t151", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"42", !"detail", !"for-loop step for `_pass`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!23 = !{!"function", !"main", !"value", !"%t32", !"kind", !"range", !"site", !"arithmetic", !"line", !"50", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!24 = !{!"function", !"main", !"value", !"%t51", !"kind", !"aligned", !"site", !"allocation", !"line", !"50", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!25 = !{!"function", !"main", !"value", !"%t51", !"kind", !"noalias", !"site", !"allocation", !"line", !"50", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!26 = !{!"function", !"main", !"value", !"%t51", !"kind", !"nonnull", !"site", !"allocation", !"line", !"50", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!27 = !{!"function", !"main", !"value", !"%t57", !"kind", !"aligned", !"site", !"allocation", !"line", !"50", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!28 = !{!"function", !"main", !"value", !"%t57", !"kind", !"nonnull", !"site", !"allocation", !"line", !"50", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!29 = !{!"function", !"main", !"value", !"%t65", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"50", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!30 = !{!"function", !"main", !"value", !"%t78", !"kind", !"range", !"site", !"arithmetic", !"line", !"52", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!31 = !{!"function", !"main", !"value", !"%t97", !"kind", !"aligned", !"site", !"allocation", !"line", !"52", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!32 = !{!"function", !"main", !"value", !"%t97", !"kind", !"noalias", !"site", !"allocation", !"line", !"52", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!33 = !{!"function", !"main", !"value", !"%t97", !"kind", !"nonnull", !"site", !"allocation", !"line", !"52", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!34 = !{!"function", !"main", !"value", !"%t103", !"kind", !"aligned", !"site", !"allocation", !"line", !"52", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!35 = !{!"function", !"main", !"value", !"%t103", !"kind", !"nonnull", !"site", !"allocation", !"line", !"52", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!36 = !{!"function", !"main", !"value", !"%t111", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"52", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!37 = !{!"function", !"main", !"value", !"%t114", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"48", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!38 = !{!"function", !"archx_dict_drop_s_i", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!39 = !{!"function", !"archx_vec_clone_s", !"value", !"%t5", !"kind", !"aligned", !"site", !"allocation", !"line", !"47", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!40 = !{!"function", !"archx_vec_clone_s", !"value", !"%t5", !"kind", !"noalias", !"site", !"allocation", !"line", !"47", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!41 = !{!"function", !"archx_vec_clone_s", !"value", !"%t5", !"kind", !"nonnull", !"site", !"allocation", !"line", !"47", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!42 = !{!"function", !"archx_vec_clone_s", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!43 = !{!"function", !"archx_vec_drop_s", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!44 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!45 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!46 = !{!"function", !"archx_str_eq", !"value", !"%rem", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"long-string branch proves len > 12 and len <= 2^32-1; len - 4 is non-negative and fits i64"}
!47 = !{!"function", !"archx_str_concat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64"}
!48 = !{!"function", !"archx_str_concat", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!49 = !{!"function", !"archx_str_from_slice", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_from_slice: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!50 = !{!"function", !"archx_dict_grow", !"value", !"%i_next", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"dict rehash loop index i < dense length; live container lengths <= MAX_ARRAY_LEN (2^47)"}
!51 = distinct !{!51, !52}
!52 = !{!"llvm.loop.unroll.disable"}
!53 = !{i32 0, i32 33}
!54 = !{i16 0, i16 17}
!55 = distinct !{!55, !52}
!56 = distinct !{!56, !52}
!57 = distinct !{!57, !52}
