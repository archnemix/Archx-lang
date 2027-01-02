; Archx LLVM IR module
source_filename = "structs_regions.archx.lang"
; archx.dialect=native version=1 source=directive

%ArchxVec = type { i64, i64, ptr }
%ArchxStr = type { i64, i64 }
%ArchxRegion = type { ptr, ptr, ptr, ptr }
%ArchxStruct_Body = type { i64, i64, i64, i64 }

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1

define internal fastcc i64 @archx_fn_15_structs_regions_7_advance(i64 %arg.n, i64 %arg.steps) {
entry:
  %frame.region.4 = alloca %ArchxRegion, align 8
  store %ArchxRegion zeroinitializer, ptr %frame.region.4, align 8
  %for.i.30 = alloca i64, align 8
  %for.last.i.31 = alloca i64, align 8
  %for.t.48 = alloca i64, align 8
  %for.last.t.49 = alloca i64, align 8
  %for.i.52 = alloca i64, align 8
  %for.last.i.53 = alloca i64, align 8
  %for.i.76 = alloca i64, align 8
  %for.last.i.77 = alloca i64, align 8
  %var.total.90 = alloca i64, align 8
  %foreach.idx.91 = alloca i64, align 8
  %t0 = icmp ugt i64 %arg.n, 140737488355328
  br i1 %t0, label %repeat.bad.1, label %repeat.ok.0
repeat.bad.1:
  call void @archx_neg_len_fail(i64 %arg.n)
  unreachable
repeat.ok.0:
  %t1 = mul nuw nsw i64 %arg.n, 8 ; archx.proof kind=no-overflow value=%t1 site=allocation line=12 detail=allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64
  %t2 = icmp eq i64 %t1, 0
  %t3 = select i1 %t2, i64 1, i64 %t1
  %t5 = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %frame.region.4, i64 %t3)
  ; archx.proof kind=disjoint value=%t5 site=region-promote line=12 detail=escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free
  %t6 = shl nuw nsw i64 %arg.n, 3 ; archx.proof kind=no-overflow value=%t6 site=allocation line=12 detail=fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64
  call void @llvm.memset.p0.i64(ptr nonnull align 16 %t5, i8 0, i64 %t6, i1 false)
  %t7 = mul nuw nsw i64 %arg.n, 8 ; archx.proof kind=no-overflow value=%t7 site=allocation line=12 detail=allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64
  %t8 = icmp eq i64 %t7, 0
  %t9 = select i1 %t8, i64 1, i64 %t7
  %t10 = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %frame.region.4, i64 %t9)
  ; archx.proof kind=disjoint value=%t10 site=region-promote line=12 detail=escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free
  %t11 = shl nuw nsw i64 %arg.n, 3 ; archx.proof kind=no-overflow value=%t11 site=allocation line=12 detail=fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64
  call void @llvm.memset.p0.i64(ptr nonnull align 16 %t10, i8 0, i64 %t11, i1 false)
  ; archx.proof kind=disjoint value=%t10 site=alias line=12 detail=SoA plane pointers %t5 and %t10 are results of separate live allocations and cannot overlap
  %t12 = mul nuw nsw i64 %arg.n, 8 ; archx.proof kind=no-overflow value=%t12 site=allocation line=12 detail=allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64
  %t13 = icmp eq i64 %t12, 0
  %t14 = select i1 %t13, i64 1, i64 %t12
  %t15 = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %frame.region.4, i64 %t14)
  ; archx.proof kind=disjoint value=%t15 site=region-promote line=12 detail=escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free
  %t16 = icmp sgt i64 %arg.n, 0
  br i1 %t16, label %fill.pre.2, label %fill.end.4
fill.pre.2:
  br label %fill.body.3
fill.body.3:
  %t17 = phi i64 [ 0, %fill.pre.2 ], [ %t18, %fill.body.3 ]
  %t19 = getelementptr inbounds i64, ptr %t15, i64 %t17
  store i64 1, ptr %t19, align 8
  %t18 = add nuw nsw i64 %t17, 1 ; archx.proof kind=loop-bound value=%t18 site=loop-step line=12 detail=fill loop index fi is in [0, %arg.n) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64
  %t20 = icmp slt i64 %t18, %arg.n
  br i1 %t20, label %fill.body.3, label %fill.end.4
fill.end.4:
  ; archx.proof kind=disjoint value=%t15 site=alias line=12 detail=SoA plane pointers %t10 and %t15 are results of separate live allocations and cannot overlap
  %t21 = mul nuw nsw i64 %arg.n, 8 ; archx.proof kind=no-overflow value=%t21 site=allocation line=12 detail=allocation element count is bounded by MAX_ARRAY_LEN (2^47) and constant element size 8 <= 24; product fits i64
  %t22 = icmp eq i64 %t21, 0
  %t23 = select i1 %t22, i64 1, i64 %t21
  %t24 = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %frame.region.4, i64 %t23)
  ; archx.proof kind=disjoint value=%t24 site=region-promote line=12 detail=escape analysis proved non-escaping SoA plane `int` does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free
  %t25 = icmp sgt i64 %arg.n, 0
  br i1 %t25, label %fill.pre.5, label %fill.end.7
fill.pre.5:
  br label %fill.body.6
fill.body.6:
  %t26 = phi i64 [ 0, %fill.pre.5 ], [ %t27, %fill.body.6 ]
  %t28 = getelementptr inbounds i64, ptr %t24, i64 %t26
  store i64 2, ptr %t28, align 8
  %t27 = add nuw nsw i64 %t26, 1 ; archx.proof kind=loop-bound value=%t27 site=loop-step line=12 detail=fill loop index fi is in [0, %arg.n) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64
  %t29 = icmp slt i64 %t27, %arg.n
  br i1 %t29, label %fill.body.6, label %fill.end.7
fill.end.7:
  ; archx.proof kind=disjoint value=%t24 site=alias line=12 detail=SoA plane pointers %t15 and %t24 are results of separate live allocations and cannot overlap
  ; archx.proof kind=disjoint value=binding:bodies:12:5 site=region-promote line=12 detail=escape analysis proved binding `bodies` of type `list[Body]` never escapes its frame; its initializer performed 4 implicit frame-region allocation(s) instead of heap malloc/free
  store i64 0, ptr %for.i.30, align 8
  store i64 0, ptr %for.last.i.31, align 8
  br label %for.cond.8
for.cond.8:
  %t32 = load i64, ptr %for.i.30, align 8
  %t33 = icmp slt i64 %t32, %arg.n
  br i1 %t33, label %for.body.9, label %for.end.11
for.body.9:
  store i64 %t32, ptr %for.last.i.31, align 8
  %t34 = load i64, ptr %for.last.i.31, align 8
  ; archx.proof kind=loop-bound value=bounds:bodies[i] site=bounds-elided line=14 detail=for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`
  %t35 = getelementptr inbounds i64, ptr %t5, i64 %t34
  %t36 = load i64, ptr %for.last.i.31, align 8
  %t37 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t36, i64 2)
  %t38 = extractvalue { i64, i1 } %t37, 0
  %t39 = extractvalue { i64, i1 } %t37, 1
  br i1 %t39, label %overflow.mul.12, label %overflow.ok.13
overflow.mul.12:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.13:
  store i64 %t38, ptr %t35, align 8
  %t40 = load i64, ptr %for.last.i.31, align 8
  ; archx.proof kind=loop-bound value=bounds:bodies[i] site=bounds-elided line=15 detail=for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`
  %t41 = getelementptr inbounds i64, ptr %t10, i64 %t40
  %t42 = load i64, ptr %for.last.i.31, align 8
  %t43 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t42, i64 3)
  %t44 = extractvalue { i64, i1 } %t43, 0
  %t45 = extractvalue { i64, i1 } %t43, 1
  br i1 %t45, label %overflow.mul.14, label %overflow.ok.15
overflow.mul.14:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.15:
  store i64 %t44, ptr %t41, align 8
  br label %for.step.10
for.step.10:
  %t46 = load i64, ptr %for.i.30, align 8
  %t47 = add nsw i64 %t46, 1 ; archx.proof kind=loop-bound value=%t47 site=loop-step line=13 detail=for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64
  store i64 %t47, ptr %for.i.30, align 8
  br label %for.cond.8
for.end.11:
  store i64 0, ptr %for.t.48, align 8
  store i64 0, ptr %for.last.t.49, align 8
  br label %for.cond.16
for.cond.16:
  %t50 = load i64, ptr %for.t.48, align 8
  %t51 = icmp slt i64 %t50, %arg.steps
  br i1 %t51, label %for.body.17, label %for.end.19
for.body.17:
  store i64 %t50, ptr %for.last.t.49, align 8
  store i64 0, ptr %for.i.52, align 8
  store i64 0, ptr %for.last.i.53, align 8
  br label %for.cond.20
for.cond.20:
  %t54 = load i64, ptr %for.i.52, align 8
  %t55 = icmp slt i64 %t54, %arg.n
  br i1 %t55, label %for.body.21, label %for.end.23
for.body.21:
  store i64 %t54, ptr %for.last.i.53, align 8
  %t56 = load i64, ptr %for.last.i.53, align 8
  ; archx.proof kind=loop-bound value=bounds:bodies[i] site=bounds-elided line=19 detail=for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`
  %t57 = getelementptr inbounds i64, ptr %t5, i64 %t56
  %t58 = load i64, ptr %t57, align 8
  %t59 = load i64, ptr %for.last.i.53, align 8
  ; archx.proof kind=loop-bound value=bounds:bodies[i] site=bounds-elided line=19 detail=for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`
  %t60 = getelementptr inbounds i64, ptr %t15, i64 %t59
  %t61 = load i64, ptr %t60, align 8
  %t62 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t58, i64 %t61)
  %t63 = extractvalue { i64, i1 } %t62, 0
  %t64 = extractvalue { i64, i1 } %t62, 1
  br i1 %t64, label %overflow.add.24, label %overflow.ok.25
overflow.add.24:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.25:
  store i64 %t63, ptr %t57, align 8
  %t65 = load i64, ptr %for.last.i.53, align 8
  ; archx.proof kind=loop-bound value=bounds:bodies[i] site=bounds-elided line=20 detail=for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`
  %t66 = getelementptr inbounds i64, ptr %t10, i64 %t65
  %t67 = load i64, ptr %t66, align 8
  %t68 = load i64, ptr %for.last.i.53, align 8
  ; archx.proof kind=loop-bound value=bounds:bodies[i] site=bounds-elided line=20 detail=for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`
  %t69 = getelementptr inbounds i64, ptr %t24, i64 %t68
  %t70 = load i64, ptr %t69, align 8
  %t71 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t67, i64 %t70)
  %t72 = extractvalue { i64, i1 } %t71, 0
  %t73 = extractvalue { i64, i1 } %t71, 1
  br i1 %t73, label %overflow.add.26, label %overflow.ok.27
overflow.add.26:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.27:
  store i64 %t72, ptr %t66, align 8
  br label %for.step.22
for.step.22:
  %t74 = load i64, ptr %for.i.52, align 8
  %t75 = add nsw i64 %t74, 1 ; archx.proof kind=loop-bound value=%t75 site=loop-step line=18 detail=for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64
  store i64 %t75, ptr %for.i.52, align 8
  br label %for.cond.20
for.end.23:
  store i64 0, ptr %for.i.76, align 8
  store i64 0, ptr %for.last.i.77, align 8
  br label %for.cond.28
for.cond.28:
  %t78 = load i64, ptr %for.i.76, align 8
  %t79 = icmp slt i64 %t78, %arg.n
  br i1 %t79, label %for.body.29, label %for.end.31
for.body.29:
  store i64 %t78, ptr %for.last.i.77, align 8
  %t80 = load i64, ptr %for.last.i.77, align 8
  ; archx.proof kind=loop-bound value=bounds:bodies[i] site=bounds-elided line=22 detail=for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`
  %t81 = getelementptr inbounds i64, ptr %t15, i64 %t80
  %t82 = load i64, ptr %t81, align 8
  %t83 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t82, i64 1)
  %t84 = extractvalue { i64, i1 } %t83, 0
  %t85 = extractvalue { i64, i1 } %t83, 1
  br i1 %t85, label %overflow.add.32, label %overflow.ok.33
overflow.add.32:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.33:
  store i64 %t84, ptr %t81, align 8
  br label %for.step.30
for.step.30:
  %t86 = load i64, ptr %for.i.76, align 8
  %t87 = add nsw i64 %t86, 4 ; archx.proof kind=loop-bound value=%t87 site=loop-step line=21 detail=for-loop step for `i`: positive constant step 4 with i < end and bounded end keeps i + step within i64
  store i64 %t87, ptr %for.i.76, align 8
  br label %for.cond.28
for.end.31:
  br label %for.step.18
for.step.18:
  %t88 = load i64, ptr %for.t.48, align 8
  %t89 = add nsw i64 %t88, 1 ; archx.proof kind=loop-bound value=%t89 site=loop-step line=17 detail=for-loop step for `t`: positive constant step 1 with i < end and bounded end keeps i + step within i64
  store i64 %t89, ptr %for.t.48, align 8
  br label %for.cond.16
for.end.19:
  store i64 0, ptr %var.total.90, align 8
  store i64 0, ptr %foreach.idx.91, align 8
  br label %foreach.cond.34
foreach.cond.34:
  %t92 = load i64, ptr %foreach.idx.91, align 8
  %t93 = icmp slt i64 %t92, %arg.n
  br i1 %t93, label %foreach.body.35, label %foreach.end.37
foreach.body.35:
  %t94 = getelementptr inbounds i64, ptr %t5, i64 %t92
  %t95 = load i64, ptr %t94, align 8
  %t96 = insertvalue %ArchxStruct_Body poison, i64 %t95, 0
  %t97 = getelementptr inbounds i64, ptr %t10, i64 %t92
  %t98 = load i64, ptr %t97, align 8
  %t99 = insertvalue %ArchxStruct_Body %t96, i64 %t98, 1
  %t100 = getelementptr inbounds i64, ptr %t15, i64 %t92
  %t101 = load i64, ptr %t100, align 8
  %t102 = insertvalue %ArchxStruct_Body %t99, i64 %t101, 2
  %t103 = getelementptr inbounds i64, ptr %t24, i64 %t92
  %t104 = load i64, ptr %t103, align 8
  %t105 = insertvalue %ArchxStruct_Body %t102, i64 %t104, 3
  %t106 = load i64, ptr %var.total.90, align 8
  %t107 = extractvalue %ArchxStruct_Body %t105, 0
  %t108 = extractvalue %ArchxStruct_Body %t105, 1
  %t109 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t107, i64 %t108)
  %t110 = extractvalue { i64, i1 } %t109, 0
  %t111 = extractvalue { i64, i1 } %t109, 1
  br i1 %t111, label %overflow.add.38, label %overflow.ok.39
overflow.add.38:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.39:
  %t112 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t106, i64 %t110)
  %t113 = extractvalue { i64, i1 } %t112, 0
  %t114 = extractvalue { i64, i1 } %t112, 1
  br i1 %t114, label %overflow.add.40, label %overflow.ok.41
overflow.add.40:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.41:
  store i64 %t113, ptr %var.total.90, align 8
  br label %foreach.step.36
foreach.step.36:
  %t115 = load i64, ptr %foreach.idx.91, align 8
  %t116 = add nsw i64 %t115, 1 ; archx.proof kind=loop-bound value=%t116 site=loop-step line=25 detail=SoA foreach index is guarded by `index < len` and len <= MAX_ARRAY_LEN (2^47); index + 1 fits i64
  store i64 %t116, ptr %foreach.idx.91, align 8
  br label %foreach.cond.34
foreach.end.37:
  %t117 = load i64, ptr %var.total.90, align 8
  %t118 = getelementptr inbounds %ArchxRegion, ptr %frame.region.4, i32 0, i32 2
  %t119 = load ptr, ptr %t118, align 8
  call fastcc void @archx_region_release_from(ptr %t119)
  ret i64 %t117
}

define internal fastcc %ArchxStr @archx_fn_15_structs_regions_13_format_report(%ArchxStr %arg.label, i64 %arg.score) {
entry:
  %func.region = alloca %ArchxRegion, align 8
  %stack.vec.0 = alloca [512 x i8], align 16
  %for.i.10 = alloca i64, align 8
  %for.last.i.11 = alloca i64, align 8
  %var.tag.20 = alloca %ArchxStr, align 8
  %bool.result.25 = alloca i1, align 1
  store %ArchxRegion zeroinitializer, ptr %func.region, align 8
  ; archx.proof kind=range value=repeat_count:64 site=repeat-check-elided line=31 detail=constant repeat count 64 lies in [0, MAX_ARRAY_LEN]
  %t1 = getelementptr inbounds [512 x i8], ptr %stack.vec.0, i64 0, i64 0
  ; archx.proof kind=aligned value=%t1 site=stack-promote line=31 detail=non-escaping list[int] with constant count 64 (512 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage
  %t2 = icmp sgt i64 64, 0
  br i1 %t2, label %fill.pre.0, label %fill.end.2
fill.pre.0:
  br label %fill.body.1
fill.body.1:
  %t3 = phi i64 [ 0, %fill.pre.0 ], [ %t4, %fill.body.1 ]
  %t5 = getelementptr inbounds i64, ptr %t1, i64 %t3
  store i64 1, ptr %t5, align 8
  %t4 = add nuw nsw i64 %t3, 1 ; archx.proof kind=loop-bound value=%t4 site=loop-step line=31 detail=fill loop index fi is in [0, 64) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64
  %t6 = icmp slt i64 %t4, 64
  br i1 %t6, label %fill.body.1, label %fill.end.2
fill.end.2:
  %t7 = insertvalue %ArchxVec poison, i64 64, 0
  %t8 = insertvalue %ArchxVec %t7, i64 -64, 1
  %t9 = insertvalue %ArchxVec %t8, ptr %t1, 2
  store i64 0, ptr %for.i.10, align 8
  store i64 0, ptr %for.last.i.11, align 8
  br label %for.cond.3
for.cond.3:
  %t12 = load i64, ptr %for.i.10, align 8
  %t13 = icmp slt i64 %t12, 64
  br i1 %t13, label %for.body.4, label %for.end.6
for.body.4:
  store i64 %t12, ptr %for.last.i.11, align 8
  %t14 = load i64, ptr %for.last.i.11, align 8
  ; archx.proof kind=loop-bound value=bounds:scratch[i] site=bounds-elided line=33 detail=for-loop induction variable `i` lies in [0, 64) and the known array length 64 satisfies 64 <= 64
  %t15 = extractvalue %ArchxVec %t9, 2
  %t16 = getelementptr inbounds i64, ptr %t15, i64 %t14
  store i64 %arg.score, ptr %t16, align 8
  br label %for.step.5
for.step.5:
  %t17 = load i64, ptr %for.i.10, align 8
  %t18 = add nsw i64 %t17, 2 ; archx.proof kind=loop-bound value=%t18 site=loop-step line=32 detail=for-loop step for `i`: positive constant step 2 with i < end and bounded end keeps i + step within i64
  store i64 %t18, ptr %for.i.10, align 8
  br label %for.cond.3
for.end.6:
  %t19 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr { i64 8030029675902271495, i64 3830898 }, %ArchxStr %arg.label, ptr %func.region)
  store %ArchxStr %t19, ptr %var.tag.20, align 8
  ; archx.proof kind=range value=bounds:scratch[0] site=bounds-elided line=35 detail=constant index 0 lies in [0, 64) of known-length array `scratch`
  %t21 = extractvalue %ArchxVec %t9, 2
  %t22 = getelementptr inbounds i64, ptr %t21, i64 0
  %t23 = load i64, ptr %t22, align 8
  %t24 = icmp eq i64 %t23, %arg.score
  store i1 false, ptr %bool.result.25, align 1
  br i1 %t24, label %bool.rhs.7, label %bool.merge.8
bool.rhs.7:
  %t26 = load %ArchxStr, ptr %var.tag.20, align 8
  %t27 = extractvalue %ArchxStr %t26, 0
  %t28 = and i64 %t27, 4294967295
  %t29 = icmp sgt i64 %t28, 7
  store i1 %t29, ptr %bool.result.25, align 1
  br label %bool.merge.8
bool.merge.8:
  %t30 = load i1, ptr %bool.result.25, align 1
  br i1 %t30, label %if.then.9, label %if.else.10
if.then.9:
  %t31 = load %ArchxStr, ptr %var.tag.20, align 8
  %t32 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t31, %ArchxStr { i64 30240117406826499, i64 0 }, ptr %func.region)
  %t33 = call fastcc %ArchxStr @archx_str_promote(%ArchxStr %t32)
  ; archx.proof kind=noalias value=%t33 site=return-promote line=36 detail=return of `str` from an active region promotes the value first: region-tagged strings (tag 2) and negative-capacity lists/composites are deep-cloned to fresh heap-owned storage before the region slab is rewound, so the returned value cannot alias the reclaimed region
  %t34 = load %ArchxStr, ptr %var.tag.20, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t34)
  %t35 = getelementptr inbounds %ArchxRegion, ptr %func.region, i32 0, i32 2
  %t36 = load ptr, ptr %t35, align 8
  call fastcc void @archx_region_release_from(ptr %t36)
  ret %ArchxStr %t33
if.else.10:
  br label %if.merge.11
if.merge.11:
  %t37 = load %ArchxStr, ptr %var.tag.20, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t37)
  call fastcc void @archx_region_rewind_root(ptr %func.region)
  %t38 = getelementptr inbounds %ArchxRegion, ptr %func.region, i32 0, i32 2
  %t39 = load ptr, ptr %t38, align 8
  call fastcc void @archx_region_release_from(ptr %t39)
  ret %ArchxStr { i64 7310026593965965323, i64 28548142444602209 }
}

define i32 @main(i32 %argc, ptr %argv) {
entry:
  %t0 = call fastcc i64 @archx_fn_15_structs_regions_7_advance(i64 32, i64 5)
  %t1 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 %t0)
  %t2 = call fastcc %ArchxStr @archx_fn_15_structs_regions_13_format_report(%ArchxStr { i64 7308332212187824138, i64 58709760767091 }, i64 %t0)
  call fastcc void @archx_str_print(%ArchxStr %t2, i1 true)
  call fastcc void @archx_str_drop(%ArchxStr %t2)
  ret i32 0
}

define private fastcc void @archx_region_release_from(ptr %first) nounwind {
entry:
  %empty = icmp eq ptr %first, null
  br i1 %empty, label %done, label %loop
loop:
  %cur = phi ptr [ %first, %entry ], [ %next, %loop ]
  %next = load ptr, ptr %cur, align 8
  call void @free(ptr %cur)
  %more = icmp ne ptr %next, null
  br i1 %more, label %loop, label %done
done:
  ret void
}

define private fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr %reg, i64 %aligned) noinline {
entry:
  %min_body = icmp slt i64 %aligned, 65536
  %body_sz = select i1 %min_body, i64 65536, i64 %aligned
  %ovf_chk = icmp sgt i64 %body_sz, 9223372036854775791
  br i1 %ovf_chk, label %oom, label %do_malloc
do_malloc:
  %tot = add nuw nsw i64 %body_sz, 16 ; archx.proof kind=range value=%tot site=runtime detail=region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16
  %blk = call noalias align 16 ptr @malloc(i64 %tot)
  %isnull = icmp eq ptr %blk, null
  br i1 %isnull, label %oom, label %ok
oom:
  call void @archx_oom_fail()
  unreachable
ok:
  store ptr null, ptr %blk, align 8
  %cap_ptr = getelementptr inbounds i8, ptr %blk, i64 8
  store i64 %body_sz, ptr %cap_ptr, align 8
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 2
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 3
  %old_tail = load ptr, ptr %tail_slot, align 8
  %has_tail = icmp ne ptr %old_tail, null
  br i1 %has_tail, label %link_tail, label %link_head
link_tail:
  store ptr %blk, ptr %old_tail, align 8
  br label %finish
link_head:
  store ptr %blk, ptr %head_slot, align 8
  br label %finish
finish:
  store ptr %blk, ptr %tail_slot, align 8
  %data = getelementptr inbounds i8, ptr %blk, i64 16
  %new_cur = getelementptr inbounds i8, ptr %data, i64 %aligned
  %new_end = getelementptr inbounds i8, ptr %data, i64 %body_sz
  %cur_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 0
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 1
  store ptr %new_cur, ptr %cur_slot, align 8
  store ptr %new_end, ptr %end_slot, align 8
  ret ptr %data
}

define private fastcc void @archx_region_rewind_root(ptr %reg) alwaysinline nounwind {
entry:
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 2
  %head = load ptr, ptr %head_slot, align 8
  %empty = icmp eq ptr %head, null
  br i1 %empty, label %done, label %rewind
rewind:
  %cap_ptr = getelementptr inbounds i8, ptr %head, i64 8
  %cap = load i64, ptr %cap_ptr, align 8
  %data = getelementptr inbounds i8, ptr %head, i64 16
  %end = getelementptr inbounds i8, ptr %data, i64 %cap
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 1
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 3
  store ptr %data, ptr %reg, align 8
  store ptr %end, ptr %end_slot, align 8
  store ptr %head, ptr %tail_slot, align 8
  br label %done
done:
  ret void
}

define private fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr %reg, i64 %aligned) noinline {
entry:
  %cur_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 0
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 1
  %tail_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 3
  %tail = load ptr, ptr %tail_slot, align 8
  %has_tail = icmp ne ptr %tail, null
  br i1 %has_tail, label %try_next_blk, label %try_head_blk
try_head_blk:
  %head_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 2
  %head = load ptr, ptr %head_slot, align 8
  br label %inspect_cand
try_next_blk:
  %tnext = load ptr, ptr %tail, align 8
  br label %inspect_cand
inspect_cand:
  %cand = phi ptr [ %head, %try_head_blk ], [ %tnext, %try_next_blk ]
  %has_cand = icmp ne ptr %cand, null
  br i1 %has_cand, label %check_cand_cap, label %slow
check_cand_cap:
  %ccap_ptr = getelementptr inbounds i8, ptr %cand, i64 8
  %ccap = load i64, ptr %ccap_ptr, align 8
  %cfits = icmp sge i64 %ccap, %aligned
  br i1 %cfits, label %reuse_cand, label %drop_stale_chain
reuse_cand:
  store ptr %cand, ptr %tail_slot, align 8
  %cdata = getelementptr inbounds i8, ptr %cand, i64 16
  %ccur = getelementptr inbounds i8, ptr %cdata, i64 %aligned
  %cend = getelementptr inbounds i8, ptr %cdata, i64 %ccap
  store ptr %ccur, ptr %cur_slot, align 8
  store ptr %cend, ptr %end_slot, align 8
  ret ptr %cdata
drop_stale_chain:
  br i1 %has_tail, label %unlink_from_tail, label %unlink_from_head
unlink_from_tail:
  store ptr null, ptr %tail, align 8
  br label %free_cand
unlink_from_head:
  %hs2 = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 2
  store ptr null, ptr %hs2, align 8
  br label %free_cand
free_cand:
  call fastcc void @archx_region_release_from(ptr %cand)
  br label %slow
slow:
  %res = call fastcc nonnull align 16 ptr @archx_region_alloc_slow(ptr %reg, i64 %aligned)
  ret ptr %res
}

define private fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %size) alwaysinline {
entry:
  %z = icmp sle i64 %size, 0
  %sz = select i1 %z, i64 16, i64 %size
  %too_big = icmp sgt i64 %sz, 9223372036854775776
  br i1 %too_big, label %oom, label %align_ok
oom:
  call void @archx_oom_fail()
  unreachable
align_ok:
  %a1 = add nuw nsw i64 %sz, 15 ; archx.proof kind=range value=%a1 site=runtime detail=region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15
  %aligned = and i64 %a1, -16
  %cur_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 0
  %end_slot = getelementptr inbounds %ArchxRegion, ptr %reg, i32 0, i32 1
  %cur = load ptr, ptr %cur_slot, align 8
  %end = load ptr, ptr %end_slot, align 8
  %cur_i = ptrtoint ptr %cur to i64
  %end_i = ptrtoint ptr %end to i64
  %rem = sub i64 %end_i, %cur_i
  %fits = icmp sge i64 %rem, %aligned
  br i1 %fits, label %fast, label %fallback
fast:
  %next = getelementptr inbounds i8, ptr %cur, i64 %aligned
  store ptr %next, ptr %cur_slot, align 8
  ret ptr %cur
fallback:
  %res = call fastcc nonnull align 16 ptr @archx_region_alloc_fallback(ptr %reg, i64 %aligned)
  ret ptr %res
}

define private fastcc void @archx_str_drop(%ArchxStr %s) alwaysinline nounwind {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %long = icmp ugt i64 %len, 12
  br i1 %long, label %chk_tag, label %done
chk_tag:
  %w1 = extractvalue %ArchxStr %s, 1
  %tag = and i64 %w1, 1
  %owned = icmp ne i64 %tag, 0
  br i1 %owned, label %do_free, label %done
do_free:
  %raw = and i64 %w1, -2
  %ptr = inttoptr i64 %raw to ptr
  call void @free(ptr %ptr)
  br label %done
done:
  ret void
}

define private fastcc %ArchxStr @archx_str_clone(%ArchxStr %s) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %long = icmp ugt i64 %len, 12
  br i1 %long, label %chk_tag, label %ret_same
chk_tag:
  %w1 = extractvalue %ArchxStr %s, 1
  %tag = and i64 %w1, 3
  %owned = icmp ne i64 %tag, 0
  br i1 %owned, label %dup_heap, label %ret_same
dup_heap:
  %src_i = and i64 %w1, -4
  %src = inttoptr i64 %src_i to ptr
  %dst = call noalias align 16 ptr @malloc(i64 %len)
  %isnull = icmp eq ptr %dst, null
  br i1 %isnull, label %oom, label %copy
oom:
  call void @archx_oom_fail()
  unreachable
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst, ptr nonnull align 1 %src, i64 %len, i1 false)
  %dst_i = ptrtoint ptr %dst to i64
  %tagged = or i64 %dst_i, 1
  %out = insertvalue %ArchxStr %s, i64 %tagged, 1
  ret %ArchxStr %out
ret_same:
  ret %ArchxStr %s
}

define private fastcc %ArchxStr @archx_str_promote(%ArchxStr %s) {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  %long = icmp ugt i64 %len, 12
  br i1 %long, label %chk_reg, label %ret_same
chk_reg:
  %w1 = extractvalue %ArchxStr %s, 1
  %tag = and i64 %w1, 3
  %is_reg = icmp eq i64 %tag, 2
  br i1 %is_reg, label %dup_heap, label %ret_same
dup_heap:
  %src_i = and i64 %w1, -4
  %src = inttoptr i64 %src_i to ptr
  %dst = call noalias align 16 ptr @malloc(i64 %len)
  %isnull = icmp eq ptr %dst, null
  br i1 %isnull, label %oom, label %copy
oom:
  call void @archx_oom_fail()
  unreachable
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst, ptr nonnull align 1 %src, i64 %len, i1 false)
  %dst_i = ptrtoint ptr %dst to i64
  %tagged = or i64 %dst_i, 1
  %out = insertvalue %ArchxStr %s, i64 %tagged, 1
  ret %ArchxStr %out
ret_same:
  ret %ArchxStr %s
}

@.fmt.pstr.nl = private unnamed_addr constant [6 x i8] c"%.*s\0A\00", align 1
@.fmt.pstr = private unnamed_addr constant [5 x i8] c"%.*s\00", align 1

define private fastcc void @archx_str_print(%ArchxStr %s, i1 %newline) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %prep_short, label %prep_long
prep_short:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %tmp4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %tmp4, align 4
  br label %emit
prep_long:
  %raw = and i64 %w1, -4
  %lptr = inttoptr i64 %raw to ptr
  br label %emit
emit:
  %data = phi ptr [ %tmp, %prep_short ], [ %lptr, %prep_long ]
  %pos = icmp ugt i64 %len, 0
  br i1 %pos, label %chk_nul, label %chk_nl
chk_nul:
  %nul = call ptr @memchr(ptr nonnull %data, i32 0, i64 %len)
  %has_nul = icmp ne ptr %nul, null
  br i1 %has_nul, label %byte_loop_pre, label %fast_printf
fast_printf:
  %len32 = trunc i64 %len to i32
  %fmt = select i1 %newline, ptr @.fmt.pstr.nl, ptr @.fmt.pstr
  %np = call i32 (ptr, ...) @printf(ptr %fmt, i32 %len32, ptr nonnull %data)
  ret void
byte_loop_pre:
  br label %byte_loop
byte_loop:
  %bi = phi i64 [ 0, %byte_loop_pre ], [ %bnext, %byte_loop ]
  %bp = getelementptr inbounds i8, ptr %data, i64 %bi
  %ch8 = load i8, ptr %bp, align 1
  %ch32 = zext i8 %ch8 to i32
  %pc = call i32 @putchar(i32 %ch32)
  %bnext = add nuw nsw i64 %bi, 1 ; archx.proof kind=loop-bound value=%bnext site=runtime detail=string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64
  %bmore = icmp ult i64 %bnext, %len
  br i1 %bmore, label %byte_loop, label %chk_nl
chk_nl:
  br i1 %newline, label %do_nl, label %done
do_nl:
  %nc = call i32 @putchar(i32 10)
  br label %done
done:
  ret void
}

define private fastcc %ArchxStr @archx_str_concat(%ArchxStr %a, %ArchxStr %b, ptr %reg) alwaysinline {
entry:
  %atmp = alloca [12 x i8], align 4
  %btmp = alloca [12 x i8], align 4
  %out_sso = alloca [16 x i8], align 8
  %aw0 = extractvalue %ArchxStr %a, 0
  %aw1 = extractvalue %ArchxStr %a, 1
  %bw0 = extractvalue %ArchxStr %b, 0
  %bw1 = extractvalue %ArchxStr %b, 1
  %alen = and i64 %aw0, 4294967295
  %blen = and i64 %bw0, 4294967295
  %az = icmp eq i64 %alen, 0
  br i1 %az, label %ret_b, label %chk_bz
ret_b:
  %b_in_reg = icmp ne ptr %reg, null
  br i1 %b_in_reg, label %ret_b_raw, label %ret_b_clone
ret_b_raw:
  %bw1_tag = and i64 %bw1, 1
  %b_owned = icmp ne i64 %bw1_tag, 0
  br i1 %b_owned, label %ret_b_clone, label %ret_b_direct
ret_b_direct:
  ret %ArchxStr %b
ret_b_clone:
  %bc = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %b)
  ret %ArchxStr %bc
chk_bz:
  %bz = icmp eq i64 %blen, 0
  br i1 %bz, label %ret_a, label %calc_tot
ret_a:
  %a_in_reg = icmp ne ptr %reg, null
  br i1 %a_in_reg, label %ret_a_raw, label %ret_a_clone
ret_a_raw:
  %aw1_tag = and i64 %aw1, 1
  %a_owned = icmp ne i64 %aw1_tag, 0
  br i1 %a_owned, label %ret_a_clone, label %ret_a_direct
ret_a_direct:
  ret %ArchxStr %a
ret_a_clone:
  %ac = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %a)
  ret %ArchxStr %ac
calc_tot:
  %tot = add nuw nsw i64 %alen, %blen ; archx.proof kind=no-overflow value=%tot site=runtime detail=32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64
  %too_big = icmp sgt i64 %tot, 2147483647
  br i1 %too_big, label %oom, label %mat_a
oom:
  call void @archx_oom_fail()
  unreachable
mat_a:
  %ashort = icmp ule i64 %alen, 12
  br i1 %ashort, label %mat_a_short, label %mat_a_long
mat_a_short:
  %ap4 = lshr i64 %aw0, 32
  %ap4_32 = trunc i64 %ap4 to i32
  store i32 %ap4_32, ptr %atmp, align 4
  %atmp4 = getelementptr inbounds i8, ptr %atmp, i64 4
  store i64 %aw1, ptr %atmp4, align 4
  br label %mat_b
mat_a_long:
  %araw = and i64 %aw1, -4
  %alptr = inttoptr i64 %araw to ptr
  br label %mat_b
mat_b:
  %aptr = phi ptr [ %atmp, %mat_a_short ], [ %alptr, %mat_a_long ]
  %bshort = icmp ule i64 %blen, 12
  br i1 %bshort, label %mat_b_short, label %mat_b_long
mat_b_short:
  %bp4 = lshr i64 %bw0, 32
  %bp4_32 = trunc i64 %bp4 to i32
  store i32 %bp4_32, ptr %btmp, align 4
  %btmp4 = getelementptr inbounds i8, ptr %btmp, i64 4
  store i64 %bw1, ptr %btmp4, align 4
  br label %build
mat_b_long:
  %braw = and i64 %bw1, -4
  %blptr = inttoptr i64 %braw to ptr
  br label %build
build:
  %bptr = phi ptr [ %btmp, %mat_b_short ], [ %blptr, %mat_b_long ]
  %fits_sso = icmp ule i64 %tot, 12
  br i1 %fits_sso, label %build_sso, label %build_long
build_sso:
  store i64 0, ptr %out_sso, align 8
  %out_sso8 = getelementptr inbounds i8, ptr %out_sso, i64 8
  store i64 0, ptr %out_sso8, align 8
  %tot32 = trunc i64 %tot to i32
  store i32 %tot32, ptr %out_sso, align 8
  %sso_dst_a = getelementptr inbounds i8, ptr %out_sso, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso_dst_a, ptr nonnull align 1 %aptr, i64 %alen, i1 false)
  %sso_dst_b = getelementptr inbounds i8, ptr %sso_dst_a, i64 %alen
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %sso_dst_b, ptr nonnull align 1 %bptr, i64 %blen, i1 false)
  %rw0 = load i64, ptr %out_sso, align 8
  %rw1 = load i64, ptr %out_sso8, align 8
  %rs0 = insertvalue %ArchxStr poison, i64 %rw0, 0
  %rs1 = insertvalue %ArchxStr %rs0, i64 %rw1, 1
  ret %ArchxStr %rs1
build_long:
  %use_reg = icmp ne ptr %reg, null
  br i1 %use_reg, label %alloc_reg, label %alloc_heap
alloc_reg:
  %rp = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %tot)
  %rp_i = ptrtoint ptr %rp to i64
  %rp_a = and i64 %rp_i, -4
  %rtagged = or i64 %rp_a, 2
  br label %copy_long
alloc_heap:
  %hp = call noalias align 16 ptr @malloc(i64 %tot)
  %hnull = icmp eq ptr %hp, null
  br i1 %hnull, label %oom, label %tag_heap
tag_heap:
  %hp_i = ptrtoint ptr %hp to i64
  %htagged = or i64 %hp_i, 1
  br label %copy_long
copy_long:
  %dst = phi ptr [ %rp, %alloc_reg ], [ %hp, %tag_heap ]
  %w1_out = phi i64 [ %rtagged, %alloc_reg ], [ %htagged, %tag_heap ]
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst, ptr nonnull align 1 %aptr, i64 %alen, i1 false)
  %dst_b = getelementptr inbounds i8, ptr %dst, i64 %alen
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dst_b, ptr nonnull align 1 %bptr, i64 %blen, i1 false)
  %pref32 = load i32, ptr %dst, align 16
  %pref64 = zext i32 %pref32 to i64
  %pref_sh = shl nuw i64 %pref64, 32 ; archx.proof kind=range value=%pref_sh site=runtime detail=archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64
  %w0_out = or i64 %tot, %pref_sh
  %ls0 = insertvalue %ArchxStr poison, i64 %w0_out, 0
  %ls1 = insertvalue %ArchxStr %ls0, i64 %w1_out, 1
  ret %ArchxStr %ls1
}

@.err.neglen = private unnamed_addr constant [53 x i8] c"archx runtime panic: invalid array/step size (%lld)\0A\00", align 1

define private void @archx_neg_len_fail(i64 %n) cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.neglen, i64 %n)
  call void @exit(i32 101)
  unreachable
}

@.err.overflow = private unnamed_addr constant [39 x i8] c"archx runtime panic: integer overflow\0A\00", align 1

define private void @archx_int_overflow_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.overflow)
  call void @exit(i32 101)
  unreachable
}

@.err.oom = private unnamed_addr constant [36 x i8] c"archx runtime panic: out of memory\0A\00", align 1

define private void @archx_oom_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.oom)
  call void @exit(i32 101)
  unreachable
}

declare i32 @printf(ptr nocapture readonly, ...)
declare noalias ptr @malloc(i64) nounwind allocsize(0)
declare void @free(ptr) nounwind
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare ptr @memchr(ptr nocapture, i32, i64) nounwind readonly
declare i32 @putchar(i32)
declare void @exit(i32) cold noreturn nounwind
@__archx_any_loc = thread_local global i64 0, align 8


!llvm.module.flags = !{!0, !1, !2, !3}
!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}

!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40, !41, !42, !43}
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
!24 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"19", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!25 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"20", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!26 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"20", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!27 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t75", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"18", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!28 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"bounds:bodies[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"22", !"detail", !"for-loop induction variable `i` lies in [0, n) and array `bodies` has length `n`"}
!29 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t87", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"21", !"detail", !"for-loop step for `i`: positive constant step 4 with i < end and bounded end keeps i + step within i64"}
!30 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t89", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"17", !"detail", !"for-loop step for `t`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!31 = !{!"function", !"archx_fn_15_structs_regions_7_advance", !"value", !"%t116", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"25", !"detail", !"SoA foreach index is guarded by `index < len` and len <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!32 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"repeat_count:64", !"kind", !"range", !"site", !"repeat-check-elided", !"line", !"31", !"detail", !"constant repeat count 64 lies in [0, MAX_ARRAY_LEN]"}
!33 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"%t1", !"kind", !"aligned", !"site", !"stack-promote", !"line", !"31", !"detail", !"non-escaping list[int] with constant count 64 (512 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage"}
!34 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"%t4", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"31", !"detail", !"fill loop index fi is in [0, 64) and count <= MAX_ARRAY_LEN (2^47); fi + 1 fits i64"}
!35 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"bounds:scratch[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"33", !"detail", !"for-loop induction variable `i` lies in [0, 64) and the known array length 64 satisfies 64 <= 64"}
!36 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"%t18", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"32", !"detail", !"for-loop step for `i`: positive constant step 2 with i < end and bounded end keeps i + step within i64"}
!37 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"bounds:scratch[0]", !"kind", !"range", !"site", !"bounds-elided", !"line", !"35", !"detail", !"constant index 0 lies in [0, 64) of known-length array `scratch`"}
!38 = !{!"function", !"archx_fn_15_structs_regions_13_format_report", !"value", !"%t33", !"kind", !"noalias", !"site", !"return-promote", !"line", !"36", !"detail", !"return of `str` from an active region promotes the value first: region-tagged strings (tag 2) and negative-capacity lists/composites are deep-cloned to fresh heap-owned storage before the region slab is rewound, so the returned value cannot alias the reclaimed region"}
!39 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!40 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!41 = !{!"function", !"archx_str_print", !"value", !"%bnext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64"}
!42 = !{!"function", !"archx_str_concat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64"}
!43 = !{!"function", !"archx_str_concat", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
