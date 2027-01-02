; Archx LLVM IR module
source_filename = "pythonic.archx.lang"
; archx.dialect=native version=1 source=directive

%ArchxVec = type { i64, i64, ptr }
%ArchxStr = type { i64, i64 }
%ArchxRegion = type { ptr, ptr, ptr, ptr }
%ArchxStruct_Stats = type { i64, double }

@.fmt.int.elem = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@.fmt.gprec = private unnamed_addr constant [5 x i8] c"%.*g\00", align 1
@.str.0 = private unnamed_addr constant [31 x i8] c"  fast pythonic native archx  \00", align 4

define internal fastcc void @archx_method_8_pythonic_5_Stats_3_add(ptr %arg.self, double %arg.value) {
entry:
  %t0 = getelementptr inbounds %ArchxStruct_Stats, ptr %arg.self, i32 0, i32 0
  %t1 = load i64, ptr %t0, align 8
  %t2 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t1, i64 1)
  %t3 = extractvalue { i64, i1 } %t2, 0
  %t4 = extractvalue { i64, i1 } %t2, 1
  br i1 %t4, label %overflow.add.0, label %overflow.ok.1
overflow.add.0:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.1:
  store i64 %t3, ptr %t0, align 8
  %t5 = getelementptr inbounds %ArchxStruct_Stats, ptr %arg.self, i32 0, i32 1
  %t6 = load double, ptr %t5, align 8
  %t7 = fadd double %t6, %arg.value
  store double %t7, ptr %t5, align 8
  ret void
}

define internal fastcc double @archx_method_8_pythonic_5_Stats_4_mean(%ArchxStruct_Stats %arg.self) {
entry:
  %ifexpr.res.6 = alloca double, align 8
  %t0 = extractvalue %ArchxStruct_Stats %arg.self, 0
  %t1 = icmp sgt i64 %t0, 0
  br i1 %t1, label %ifexpr.then.0, label %ifexpr.else.1
ifexpr.then.0:
  %t2 = extractvalue %ArchxStruct_Stats %arg.self, 1
  %t3 = extractvalue %ArchxStruct_Stats %arg.self, 0
  %t4 = sitofp i64 %t3 to double
  %t5 = fdiv double %t2, %t4
  store double %t5, ptr %ifexpr.res.6, align 8
  br label %ifexpr.merge.2
ifexpr.else.1:
  store double 0x0000000000000000, ptr %ifexpr.res.6, align 8
  br label %ifexpr.merge.2
ifexpr.merge.2:
  %t7 = load double, ptr %ifexpr.res.6, align 8
  ret double %t7
}

define internal fastcc i64 @archx_fn_8_pythonic_13_countdown_sum(i64 %arg.start) {
entry:
  %var.acc.0 = alloca i64, align 8
  %for.k.4 = alloca i64, align 8
  %for.last.k.5 = alloca i64, align 8
  store i64 0, ptr %var.acc.0, align 8
  %t1 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 2)
  %t2 = extractvalue { i64, i1 } %t1, 0
  %t3 = extractvalue { i64, i1 } %t1, 1
  br i1 %t3, label %overflow.neg.0, label %overflow.ok.1
overflow.neg.0:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.1:
  store i64 %arg.start, ptr %for.k.4, align 8
  store i64 %arg.start, ptr %for.last.k.5, align 8
  br label %for.cond.2
for.cond.2:
  %t6 = load i64, ptr %for.k.4, align 8
  %t7 = icmp sgt i64 %t6, 0
  br i1 %t7, label %for.body.3, label %for.end.5
for.body.3:
  store i64 %t6, ptr %for.last.k.5, align 8
  %t8 = load i64, ptr %var.acc.0, align 8
  %t9 = load i64, ptr %for.last.k.5, align 8
  %t10 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t8, i64 %t9)
  %t11 = extractvalue { i64, i1 } %t10, 0
  %t12 = extractvalue { i64, i1 } %t10, 1
  br i1 %t12, label %overflow.add.6, label %overflow.ok.7
overflow.add.6:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.7:
  store i64 %t11, ptr %var.acc.0, align 8
  br label %for.step.4
for.step.4:
  %t13 = load i64, ptr %for.k.4, align 8
  %t14 = add i64 %t13, %t2
  store i64 %t14, ptr %for.k.4, align 8
  br label %for.cond.2
for.end.5:
  %t15 = load i64, ptr %var.acc.0, align 8
  ret i64 %t15
}

define i32 @main(i32 %argc, ptr %argv) {
entry:
  %func.region = alloca %ArchxRegion, align 8
  %var.stats.2 = alloca %ArchxStruct_Stats, align 8
  %var.samples.7 = alloca %ArchxVec, align 8
  %for.i.8 = alloca i64, align 8
  %for.last.i.9 = alloca i64, align 8
  %enum.pos.60 = alloca i64, align 8
  %var.idx.66 = alloca i64, align 8
  %frame.region.82 = alloca %ArchxRegion, align 8
  store %ArchxRegion zeroinitializer, ptr %frame.region.82, align 8
  %var.words.85 = alloca %ArchxVec, align 8
  %for.i.108 = alloca i64, align 8
  %for.last.i.109 = alloca i64, align 8
  store %ArchxRegion zeroinitializer, ptr %func.region, align 8
  %t0 = insertvalue %ArchxStruct_Stats poison, i64 0, 0
  %t1 = insertvalue %ArchxStruct_Stats %t0, double 0x0000000000000000, 1
  store %ArchxStruct_Stats %t1, ptr %var.stats.2, align 8
  %t3 = insertvalue %ArchxVec poison, i64 0, 0
  %t4 = insertvalue %ArchxVec %t3, i64 0, 1
  %t5 = insertvalue %ArchxVec %t4, ptr null, 2
  %t6 = call fastcc %ArchxVec @archx_vec_clone_f(%ArchxVec %t5)
  store %ArchxVec %t6, ptr %var.samples.7, align 8
  store i64 1, ptr %for.i.8, align 8
  store i64 1, ptr %for.last.i.9, align 8
  br label %for.cond.0
for.cond.0:
  %t10 = load i64, ptr %for.i.8, align 8
  %t11 = icmp slt i64 %t10, 6
  br i1 %t11, label %for.body.1, label %for.end.3
for.body.1:
  store i64 %t10, ptr %for.last.i.9, align 8
  %t12 = load i64, ptr %for.last.i.9, align 8
  %t13 = sitofp i64 %t12 to double
  %t14 = fmul double %t13, 0x3FF8000000000000
  %t15 = load %ArchxVec, ptr %var.samples.7, align 8
  %t16 = extractvalue %ArchxVec %t15, 0
  %t17 = extractvalue %ArchxVec %t15, 1
  %t18 = extractvalue %ArchxVec %t15, 2
  %t19 = icmp slt i64 %t17, 0
  %t20 = sub nsw i64 0, %t17 ; archx.proof kind=range value=%t20 site=arithmetic line=25 detail=ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64
  %t21 = select i1 %t19, i64 %t20, i64 %t17
  %t22 = icmp sge i64 %t16, %t21
  br i1 %t22, label %push.grow.4, label %push.store.5
push.grow.4:
  %t23 = icmp sge i64 %t16, 140737488355328
  br i1 %t23, label %push.oom.6, label %push.calc.7
push.oom.6:
  call void @archx_oom_fail()
  unreachable
push.calc.7:
  %t24 = icmp eq i64 %t21, 0
  %t25 = shl i64 %t21, 1
  %t26 = select i1 %t24, i64 4, i64 %t25
  %t27 = icmp sgt i64 %t26, 140737488355328
  %t28 = select i1 %t27, i64 140737488355328, i64 %t26
  %t29 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t28, i64 8)
  %t30 = extractvalue { i64, i1 } %t29, 0
  %t31 = extractvalue { i64, i1 } %t29, 1
  br i1 %t31, label %mul.oom.8, label %mul.ok.9
mul.oom.8:
  call void @archx_oom_fail()
  unreachable
mul.ok.9:
  %t32 = icmp eq i64 %t30, 0
  %t33 = select i1 %t32, i64 1, i64 %t30
  br i1 %t19, label %push.grow.from_reg.10, label %push.grow.from_heap.11
push.grow.from_reg.10:
  %t34 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t16, i64 8)
  %t35 = extractvalue { i64, i1 } %t34, 0
  %t36 = extractvalue { i64, i1 } %t34, 1
  br i1 %t36, label %mul.oom.12, label %mul.ok.13
mul.oom.12:
  call void @archx_oom_fail()
  unreachable
mul.ok.13:
  %t37 = icmp eq i64 %t35, 0
  %t38 = select i1 %t37, i64 1, i64 %t35
  %t39 = call noalias align 16 ptr @malloc(i64 %t33) ; archx.proof kind=aligned value=%t39 site=allocation line=25 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t40 = icmp eq ptr %t39, null
  br i1 %t40, label %alloc.oom.15, label %alloc.ok.14
alloc.oom.15:
  call void @archx_oom_fail()
  unreachable
alloc.ok.14:
  ; archx.proof kind=noalias value=%t39 site=allocation line=25 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t39 site=allocation line=25 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t41 = icmp sgt i64 %t38, 0
  br i1 %t41, label %push.reg.copy.16, label %push.reg.copied.17
push.reg.copy.16:
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %t39, ptr align 8 %t18, i64 %t38, i1 false)
  br label %push.reg.copied.17
push.reg.copied.17:
  %t42 = insertvalue %ArchxVec poison, i64 %t16, 0
  %t43 = insertvalue %ArchxVec %t42, i64 %t28, 1
  %t44 = insertvalue %ArchxVec %t43, ptr %t39, 2
  store %ArchxVec %t44, ptr %var.samples.7, align 8
  br label %push.store.5
push.grow.from_heap.11:
  %t45 = call align 16 ptr @realloc(ptr %t18, i64 %t33) ; archx.proof kind=aligned value=%t45 site=allocation line=25 detail=realloc preserves the 16-byte Archx allocation alignment (declared align 16)
  %t46 = icmp eq ptr %t45, null
  br i1 %t46, label %realloc.oom.19, label %realloc.ok.18
realloc.oom.19:
  call void @archx_oom_fail()
  unreachable
realloc.ok.18:
  ; archx.proof kind=nonnull value=%t45 site=allocation line=25 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t47 = insertvalue %ArchxVec poison, i64 %t16, 0
  %t48 = insertvalue %ArchxVec %t47, i64 %t28, 1
  %t49 = insertvalue %ArchxVec %t48, ptr %t45, 2
  store %ArchxVec %t49, ptr %var.samples.7, align 8
  br label %push.store.5
push.store.5:
  %t50 = load %ArchxVec, ptr %var.samples.7, align 8
  %t51 = extractvalue %ArchxVec %t50, 2
  %t52 = getelementptr inbounds double, ptr %t51, i64 %t16
  store double %t14, ptr %t52, align 8
  %t53 = add nsw i64 %t16, 1 ; archx.proof kind=loop-bound value=%t53 site=loop-step line=25 detail=live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64
  %t54 = insertvalue %ArchxVec %t50, i64 %t53, 0
  store %ArchxVec %t54, ptr %var.samples.7, align 8
  br label %for.step.2
for.step.2:
  %t55 = load i64, ptr %for.i.8, align 8
  %t56 = add nsw i64 %t55, 1 ; archx.proof kind=loop-bound value=%t56 site=loop-step line=24 detail=for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64
  store i64 %t56, ptr %for.i.8, align 8
  br label %for.cond.0
for.end.3:
  %t57 = load %ArchxVec, ptr %var.samples.7, align 8
  %t58 = extractvalue %ArchxVec %t57, 0
  %t59 = extractvalue %ArchxVec %t57, 2
  store i64 0, ptr %enum.pos.60, align 8
  br label %enum.cond.20
enum.cond.20:
  %t61 = load i64, ptr %enum.pos.60, align 8
  %t62 = icmp slt i64 %t61, %t58
  br i1 %t62, label %enum.body.21, label %enum.end.23
enum.body.21:
  %t63 = add i64 1, %t61
  %t64 = getelementptr inbounds double, ptr %t59, i64 %t61
  %t65 = load double, ptr %t64, align 8
  store i64 %t63, ptr %var.idx.66, align 8
  call fastcc void @archx_method_8_pythonic_5_Stats_3_add(ptr %var.stats.2, double %t65)
  %t67 = load i64, ptr %var.idx.66, align 8
  %t68 = load %ArchxVec, ptr %var.samples.7, align 8
  %t69 = extractvalue %ArchxVec %t68, 0
  %t70 = icmp eq i64 %t67, %t69
  br i1 %t70, label %if.then.24, label %if.else.25
if.then.24:
  %t71 = load i64, ptr %var.idx.66, align 8
  %t72 = call fastcc %ArchxStr @archx_str_from_int(i64 %t71, ptr null)
  %t73 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr { i64 8101238451258523656, i64 589325676 }, %ArchxStr %t72, ptr null)
  %t74 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t73, %ArchxStr { i64 9074406902988803, i64 0 }, ptr null)
  %t75 = call fastcc %ArchxStr @archx_str_from_float(double %t65, ptr null)
  %t76 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t74, %ArchxStr %t75, ptr null)
  call fastcc void @archx_str_print(%ArchxStr %t76, i1 true)
  call fastcc void @archx_str_drop(%ArchxStr %t76)
  call fastcc void @archx_str_drop(%ArchxStr %t75)
  call fastcc void @archx_str_drop(%ArchxStr %t74)
  call fastcc void @archx_str_drop(%ArchxStr %t73)
  call fastcc void @archx_str_drop(%ArchxStr %t72)
  br label %if.merge.26
if.else.25:
  br label %if.merge.26
if.merge.26:
  br label %enum.step.22
enum.step.22:
  %t77 = load i64, ptr %enum.pos.60, align 8
  %t78 = add nsw i64 %t77, 1 ; archx.proof kind=loop-bound value=%t78 site=loop-step line=27 detail=foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64
  store i64 %t78, ptr %enum.pos.60, align 8
  br label %enum.cond.20
enum.end.23:
  %t79 = ptrtoint ptr @.str.0 to i64
  %t80 = insertvalue %ArchxStr poison, i64 7018332391114539038, 0
  %t81 = insertvalue %ArchxStr %t80, i64 %t79, 1
  %t83 = call fastcc %ArchxStr @archx_str_strip_chars(%ArchxStr %t81, %ArchxStr zeroinitializer, i64 0, ptr %frame.region.82)
  %t84 = call fastcc %ArchxVec @archx_str_split_ws(%ArchxStr %t83)
  ; archx.proof kind=disjoint value=%t84 site=region-promote line=32 detail=escape analysis proved binding `words` of type `list[str]` never escapes its frame; its initializer performed 1 implicit frame-region allocation(s) instead of heap malloc/free
  call fastcc void @archx_str_drop(%ArchxStr %t83)
  store %ArchxVec %t84, ptr %var.words.85, align 8
  %t86 = load %ArchxVec, ptr %var.words.85, align 8
  %t87 = extractvalue %ArchxVec %t86, 0
  %t88 = load %ArchxVec, ptr %var.words.85, align 8
  %t89 = extractvalue %ArchxVec %t88, 0
  %t90 = icmp uge i64 0, %t89
  br i1 %t90, label %idx.oob.28, label %idx.ok.27
idx.oob.28:
  call void @archx_bounds_fail(i64 0, i64 %t89)
  unreachable
idx.ok.27:
  %t91 = extractvalue %ArchxVec %t88, 2
  %t92 = getelementptr inbounds %ArchxStr, ptr %t91, i64 0
  %t93 = load %ArchxStr, ptr %t92, align 8
  %t94 = call fastcc %ArchxStr @archx_str_case(%ArchxStr %t93, i1 true, ptr null)
  call fastcc void @archx_str_print(%ArchxStr { i64 7237970108029599750, i64 14963 }, i1 false)
  call fastcc void @archx_str_print(%ArchxStr { i64 9143676135538691, i64 0 }, i1 false)
  %t95 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t87)
  call fastcc void @archx_str_print(%ArchxStr { i64 9143676135538691, i64 0 }, i1 false)
  call fastcc void @archx_str_print(%ArchxStr %t94, i1 false)
  %t96 = call i32 @putchar(i32 10)
  call fastcc void @archx_str_drop(%ArchxStr %t94)
  ; archx.proof kind=range value=repeat_count:1000 site=repeat-check-elided line=36 detail=constant repeat count 1000 lies in [0, MAX_ARRAY_LEN]
  %t97 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 1000, i64 8)
  %t98 = extractvalue { i64, i1 } %t97, 0
  %t99 = extractvalue { i64, i1 } %t97, 1
  br i1 %t99, label %mul.oom.29, label %mul.ok.30
mul.oom.29:
  call void @archx_oom_fail()
  unreachable
mul.ok.30:
  %t100 = icmp eq i64 %t98, 0
  %t101 = select i1 %t100, i64 1, i64 %t98
  %t102 = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %func.region, i64 %t101)
  ; archx.proof kind=disjoint value=%t102 site=region-promote line=36 detail=escape analysis proved non-escaping list[int] repeat with dynamic count does not outlive its frame; the buffer is bump-allocated in the explicit lexical region instead of malloc and has no free
  %t103 = sub nsw i64 0, 1000 ; archx.proof kind=range value=%t103 site=arithmetic line=36 detail=emit_repeat_count_check guarantees 0 <= count <= MAX_ARRAY_LEN (2^47), so -count fits i64
  %t104 = shl nuw nsw i64 1000, 3 ; archx.proof kind=no-overflow value=%t104 site=allocation line=36 detail=fill count is validated by emit_repeat_count_check in [0, MAX_ARRAY_LEN] (2^47); count << 3 fits i64
  call void @llvm.memset.p0.i64(ptr nonnull align 16 %t102, i8 0, i64 %t104, i1 false)
  %t105 = insertvalue %ArchxVec poison, i64 1000, 0
  %t106 = insertvalue %ArchxVec %t105, i64 %t103, 1
  %t107 = insertvalue %ArchxVec %t106, ptr %t102, 2
  store i64 0, ptr %for.i.108, align 8
  store i64 0, ptr %for.last.i.109, align 8
  br label %for.cond.31
for.cond.31:
  %t110 = load i64, ptr %for.i.108, align 8
  %t111 = icmp slt i64 %t110, 1000
  br i1 %t111, label %for.body.32, label %for.end.34
for.body.32:
  store i64 %t110, ptr %for.last.i.109, align 8
  %t112 = load i64, ptr %for.last.i.109, align 8
  ; archx.proof kind=loop-bound value=bounds:buf[i] site=bounds-elided line=38 detail=for-loop induction variable `i` is bounded by `len(buf)`; the array length does not change in the loop body
  %t113 = extractvalue %ArchxVec %t107, 2
  %t114 = getelementptr inbounds i64, ptr %t113, i64 %t112
  %t115 = load i64, ptr %for.last.i.109, align 8
  %t116 = icmp eq i64 10, 0
  br i1 %t116, label %fdiv.zero.35, label %fdiv.ok.36
fdiv.zero.35:
  call void @archx_div_zero_fail()
  unreachable
fdiv.ok.36:
  %t117 = icmp eq i64 %t115, -9223372036854775808
  %t118 = icmp eq i64 10, -1
  %t119 = and i1 %t117, %t118
  %t120 = select i1 %t119, i64 1, i64 10
  br i1 %t119, label %fdiv.overflow.37, label %fdiv.noovf.38
fdiv.overflow.37:
  call void @archx_int_overflow_fail()
  unreachable
fdiv.noovf.38:
  %t121 = sdiv i64 %t115, %t120
  %t122 = srem i64 %t115, %t120
  %t123 = icmp ne i64 %t122, 0
  %t124 = xor i64 %t115, 10
  %t125 = icmp slt i64 %t124, 0
  %t126 = and i1 %t123, %t125
  %t127 = zext i1 %t126 to i64
  %t128 = sub i64 %t121, %t127
  store i64 %t128, ptr %t114, align 8
  br label %for.step.33
for.step.33:
  %t129 = load i64, ptr %for.i.108, align 8
  %t130 = add nsw i64 %t129, 100 ; archx.proof kind=loop-bound value=%t130 site=loop-step line=37 detail=for-loop step for `i`: positive constant step 100 with i < end and bounded end keeps i + step within i64
  store i64 %t130, ptr %for.i.108, align 8
  br label %for.cond.31
for.end.34:
  %t131 = load %ArchxStruct_Stats, ptr %var.stats.2, align 8
  %t132 = call fastcc double @archx_method_8_pythonic_5_Stats_4_mean(%ArchxStruct_Stats %t131)
  %t133 = call fastcc %ArchxStr @archx_str_from_float(double %t132, ptr %func.region)
  %t134 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr { i64 7953749935738847237, i64 61 }, %ArchxStr %t133, ptr %func.region)
  %t135 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t134, %ArchxStr { i64 8026294334255005708, i64 4426606804062203509 }, ptr %func.region)
  %t136 = call fastcc i64 @archx_fn_8_pythonic_13_countdown_sum(i64 10)
  %t137 = call fastcc %ArchxStr @archx_str_from_int(i64 %t136, ptr %func.region)
  %t138 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t135, %ArchxStr %t137, ptr %func.region)
  %t139 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t138, %ArchxStr { i64 8458358423505862665, i64 262801471846 }, ptr %func.region)
  ; archx.proof kind=range value=bounds:buf[900] site=bounds-elided line=1 detail=constant index 900 lies in [0, 1000) of known-length array `buf`
  %t140 = extractvalue %ArchxVec %t107, 2
  %t141 = getelementptr inbounds i64, ptr %t140, i64 900
  %t142 = load i64, ptr %t141, align 8
  %t143 = call fastcc %ArchxStr @archx_str_from_int(i64 %t142, ptr %func.region)
  %t144 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t139, %ArchxStr %t143, ptr %func.region)
  call fastcc void @archx_str_print(%ArchxStr %t144, i1 true)
  call fastcc void @archx_str_drop(%ArchxStr %t144)
  call fastcc void @archx_str_drop(%ArchxStr %t143)
  call fastcc void @archx_str_drop(%ArchxStr %t139)
  call fastcc void @archx_str_drop(%ArchxStr %t138)
  call fastcc void @archx_str_drop(%ArchxStr %t137)
  call fastcc void @archx_str_drop(%ArchxStr %t135)
  call fastcc void @archx_str_drop(%ArchxStr %t134)
  call fastcc void @archx_str_drop(%ArchxStr %t133)
  call fastcc void @archx_region_rewind_root(ptr %func.region)
  %t145 = load %ArchxVec, ptr %var.samples.7, align 8
  %t146 = extractvalue %ArchxVec %t145, 1
  %t147 = icmp sgt i64 %t146, 0
  br i1 %t147, label %drop.vec.free.39, label %drop.vec.done.40
drop.vec.free.39:
  %t148 = extractvalue %ArchxVec %t145, 2
  call void @free(ptr %t148)
  br label %drop.vec.done.40
drop.vec.done.40:
  %t149 = load %ArchxVec, ptr %var.words.85, align 8
  call fastcc void @archx_vec_drop_s(%ArchxVec %t149)
  %t150 = getelementptr inbounds %ArchxRegion, ptr %func.region, i32 0, i32 2
  %t151 = load ptr, ptr %t150, align 8
  call fastcc void @archx_region_release_from(ptr %t151)
  %t152 = getelementptr inbounds %ArchxRegion, ptr %frame.region.82, i32 0, i32 2
  %t153 = load ptr, ptr %t152, align 8
  call fastcc void @archx_region_release_from(ptr %t153)
  ret i32 0
}

define private fastcc %ArchxVec @archx_vec_clone_f(%ArchxVec %v) {
entry:
  %len = extractvalue %ArchxVec %v, 0
  %src = extractvalue %ArchxVec %v, 2
  %empty = icmp sle i64 %len, 0
  br i1 %empty, label %ret.empty, label %alloc
ret.empty:
  ret %ArchxVec zeroinitializer
alloc:
  %t0 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %len, i64 8)
  %t1 = extractvalue { i64, i1 } %t0, 0
  %t2 = extractvalue { i64, i1 } %t0, 1
  br i1 %t2, label %mul.oom.0, label %mul.ok.1
mul.oom.0:
  call void @archx_oom_fail()
  unreachable
mul.ok.1:
  %t3 = icmp eq i64 %t1, 0
  %t4 = select i1 %t3, i64 1, i64 %t1
  %t5 = call noalias align 16 ptr @malloc(i64 %t4) ; archx.proof kind=aligned value=%t5 site=allocation line=23 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t6 = icmp eq ptr %t5, null
  br i1 %t6, label %alloc.oom.3, label %alloc.ok.2
alloc.oom.3:
  call void @archx_oom_fail()
  unreachable
alloc.ok.2:
  ; archx.proof kind=noalias value=%t5 site=allocation line=23 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t5 site=allocation line=23 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %t5, ptr nonnull align 1 %src, i64 %t4, i1 false)
  br label %finish
finish:
  %t7 = insertvalue %ArchxVec poison, i64 %len, 0
  %t8 = insertvalue %ArchxVec %t7, i64 %len, 1
  %t9 = insertvalue %ArchxVec %t8, ptr %t5, 2
  ret %ArchxVec %t9
}

define private fastcc void @archx_vec_drop_s(%ArchxVec %v) nounwind {
entry:
  %len = extractvalue %ArchxVec %v, 0
  %cap = extractvalue %ArchxVec %v, 1
  %data = extractvalue %ArchxVec %v, 2
  %has_elems = icmp sgt i64 %len, 0
  br i1 %has_elems, label %loop.pre, label %check.free
loop.pre:
  br label %loop
loop:
  %i = phi i64 [ 0, %loop.pre ], [ %inext, %loop.latch ]
  %ep = getelementptr inbounds %ArchxStr, ptr %data, i64 %i
  %t0 = load %ArchxStr, ptr %ep, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t0)
  br label %loop.latch
loop.latch:
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  %more = icmp slt i64 %inext, %len
  br i1 %more, label %loop, label %check.free
check.free:
  %is_heap = icmp sgt i64 %cap, 0
  br i1 %is_heap, label %do.free, label %done
do.free:
  call void @free(ptr %data)
  br label %done
done:
  ret void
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

@.err.bounds = private unnamed_addr constant [63 x i8] c"archx runtime panic: index %lld out of bounds for length %lld\0A\00", align 1

define private void @archx_bounds_fail(i64 %idx, i64 %len) cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.bounds, i64 %idx, i64 %len)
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

@.err.divz = private unnamed_addr constant [39 x i8] c"archx runtime panic: division by zero\0A\00", align 1

define private void @archx_div_zero_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.divz)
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
declare ptr @realloc(ptr, i64) nounwind allocsize(1)
declare void @free(ptr) nounwind
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare ptr @memchr(ptr nocapture, i32, i64) nounwind readonly
declare i32 @putchar(i32)
declare void @exit(i32) cold noreturn nounwind

define private fastcc %ArchxStr @archx_str_from_slice(ptr %src, i64 %len, ptr %reg) {
entry:
  %sso = alloca [16 x i8], align 8
  %z = icmp sle i64 %len, 0
  br i1 %z, label %ret_empty, label %chk_big
ret_empty:
  ret %ArchxStr zeroinitializer
chk_big:
  %big = icmp sgt i64 %len, 2147483647
  br i1 %big, label %oom, label %chk_sso
oom:
  call void @archx_oom_fail()
  unreachable
chk_sso:
  %short = icmp ule i64 %len, 12
  br i1 %short, label %pack_sso, label %build_long
pack_sso:
  store i64 0, ptr %sso, align 8
  %sso8 = getelementptr inbounds i8, ptr %sso, i64 8
  store i64 0, ptr %sso8, align 8
  %len32 = trunc i64 %len to i32
  store i32 %len32, ptr %sso, align 8
  %sso4 = getelementptr inbounds i8, ptr %sso, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 4 %sso4, ptr nonnull align 1 %src, i64 %len, i1 false)
  %sw0 = load i64, ptr %sso, align 8
  %sw1 = load i64, ptr %sso8, align 8
  %ss0 = insertvalue %ArchxStr poison, i64 %sw0, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %sw1, 1
  ret %ArchxStr %ss1
build_long:
  %use_reg = icmp ne ptr %reg, null
  br i1 %use_reg, label %alloc_reg, label %alloc_heap
alloc_reg:
  %rp = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %len)
  %rp_i = ptrtoint ptr %rp to i64
  %rp_a = and i64 %rp_i, -4
  %rtagged = or i64 %rp_a, 2
  br label %copy_long
alloc_heap:
  %hp = call noalias align 16 ptr @malloc(i64 %len)
  %hnull = icmp eq ptr %hp, null
  br i1 %hnull, label %oom, label %tag_heap
tag_heap:
  %hp_i = ptrtoint ptr %hp to i64
  %htagged = or i64 %hp_i, 1
  br label %copy_long
copy_long:
  %dst = phi ptr [ %rp, %alloc_reg ], [ %hp, %tag_heap ]
  %w1_out = phi i64 [ %rtagged, %alloc_reg ], [ %htagged, %tag_heap ]
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 16 %dst, ptr nonnull align 1 %src, i64 %len, i1 false)
  %pref32 = load i32, ptr %dst, align 16
  %pref64 = zext i32 %pref32 to i64
  %pref_sh = shl nuw i64 %pref64, 32 ; archx.proof kind=range value=%pref_sh site=runtime detail=archx_str_from_slice: zero-extended small prefix/byte shifted left 32 fits u64/i64
  %w0_out = or i64 %len, %pref_sh
  %ls0 = insertvalue %ArchxStr poison, i64 %w0_out, 0
  %ls1 = insertvalue %ArchxStr %ls0, i64 %w1_out, 1
  ret %ArchxStr %ls1
}

@archx_sub_c5 = private unnamed_addr constant [770 x i8] [i8 5, i8 2, i8 6, i8 5, i8 6, i8 2, i8 7, i8 4, i8 4, i8 3, i8 3, i8 5, i8 5, i8 6, i8 2, i8 8, i8 1, i8 7, i8 9, i8 1, i8 4, i8 6, i8 0, i8 5, i8 2, i8 8, i8 6, i8 8, i8 3, i8 5, i8 7, i8 8, i8 0, i8 9, i8 2, i8 2, i8 5, i8 6, i8 5, i8 4, i8 4, i8 5, i8 7, i8 6, i8 7, i8 2, i8 4, i8 2, i8 9, i8 7, i8 2, i8 0, i8 9, i8 0, i8 7, i8 3, i8 6, i8 2, i8 0, i8 7, i8 5, i8 0, i8 2, i8 4, i8 6, i8 1, i8 1, i8 4, i8 9, i8 9, i8 0, i8 8, i8 4, i8 6, i8 6, i8 3, i8 9, i8 9, i8 8, i8 9, i8 5, i8 3, i8 3, i8 7, i8 9, i8 8, i8 3, i8 7, i8 3, i8 8, i8 5, i8 5, i8 9, i8 0, i8 5, i8 2, i8 7, i8 6, i8 1, i8 8, i8 3, i8 7, i8 2, i8 6, i8 8, i8 7, i8 3, i8 0, i8 1, i8 5, i8 4, i8 1, i8 0, i8 1, i8 1, i8 9, i8 8, i8 4, i8 0, i8 5, i8 1, i8 3, i8 1, i8 9, i8 9, i8 1, i8 1, i8 5, i8 5, i8 0, i8 6, i8 6, i8 5, i8 2, i8 1, i8 5, i8 8, i8 5, i8 7, i8 1, i8 7, i8 7, i8 7, i8 6, i8 2, i8 7, i8 9, i8 7, i8 1, i8 0, i8 7, i8 4, i8 6, i8 3, i8 3, i8 5, i8 9, i8 9, i8 6, i8 9, i8 6, i8 4, i8 4, i8 3, i8 7, i8 3, i8 0, i8 2, i8 8, i8 7, i8 7, i8 4, i8 8, i8 0, i8 6, i8 5, i8 6, i8 4, i8 7, i8 8, i8 7, i8 4, i8 2, i8 7, i8 2, i8 9, i8 5, i8 7, i8 3, i8 6, i8 7, i8 7, i8 0, i8 3, i8 7, i8 4, i8 2, i8 5, i8 2, i8 8, i8 9, i8 4, i8 0, i8 9, i8 7, i8 4, i8 2, i8 9, i8 2, i8 3, i8 8, i8 1, i8 3, i8 7, i8 7, i8 2, i8 2, i8 4, i8 3, i8 8, i8 7, i8 0, i8 3, i8 5, i8 7, i8 9, i8 0, i8 8, i8 9, i8 6, i8 1, i8 6, i8 0, i8 5, i8 1, i8 1, i8 0, i8 6, i8 0, i8 1, i8 0, i8 6, i8 0, i8 8, i8 6, i8 3, i8 8, i8 5, i8 4, i8 3, i8 9, i8 8, i8 2, i8 8, i8 3, i8 2, i8 9, i8 0, i8 6, i8 3, i8 9, i8 1, i8 3, i8 4, i8 2, i8 3, i8 8, i8 0, i8 2, i8 7, i8 5, i8 3, i8 3, i8 3, i8 5, i8 7, i8 4, i8 4, i8 8, i8 6, i8 2, i8 2, i8 2, i8 3, i8 3, i8 3, i8 0, i8 7, i8 1, i8 9, i8 4, i8 7, i8 0, i8 1, i8 7, i8 0, i8 1, i8 8, i8 6, i8 2, i8 0, i8 9, i8 7, i8 3, i8 9, i8 1, i8 0, i8 2, i8 7, i8 4, i8 3, i8 9, i8 4, i8 6, i8 2, i8 5, i8 3, i8 0, i8 8, i8 4, i8 3, i8 1, i8 0, i8 5, i8 5, i8 1, i8 1, i8 6, i8 8, i8 3, i8 2, i8 5, i8 5, i8 3, i8 9, i8 5, i8 1, i8 0, i8 8, i8 7, i8 6, i8 2, i8 7, i8 4, i8 1, i8 0, i8 9, i8 6, i8 8, i8 7, i8 4, i8 1, i8 7, i8 5, i8 7, i8 4, i8 2, i8 5, i8 4, i8 2, i8 3, i8 3, i8 6, i8 5, i8 6, i8 1, i8 4, i8 0, i8 8, i8 0, i8 9, i8 0, i8 4, i8 9, i8 8, i8 9, i8 1, i8 3, i8 9, i8 1, i8 4, i8 5, i8 9, i8 9, i8 9, i8 9, i8 0, i8 7, i8 9, i8 2, i8 1, i8 0, i8 8, i8 4, i8 7, i8 2, i8 1, i8 1, i8 0, i8 4, i8 4, i8 4, i8 5, i8 6, i8 5, i8 4, i8 5, i8 0, i8 3, i8 9, i8 2, i8 3, i8 5, i8 5, i8 4, i8 2, i8 9, i8 4, i8 1, i8 9, i8 5, i8 1, i8 7, i8 2, i8 5, i8 4, i8 9, i8 1, i8 3, i8 9, i8 4, i8 2, i8 6, i8 0, i8 1, i8 3, i8 0, i8 6, i8 5, i8 9, i8 3, i8 0, i8 7, i8 8, i8 1, i8 8, i8 6, i8 7, i8 6, i8 8, i8 6, i8 6, i8 5, i8 5, i8 8, i8 5, i8 6, i8 6, i8 2, i8 0, i8 1, i8 7, i8 1, i8 1, i8 9, i8 5, i8 5, i8 6, i8 5, i8 8, i8 3, i8 2, i8 6, i8 2, i8 1, i8 4, i8 7, i8 0, i8 8, i8 9, i8 3, i8 5, i8 8, i8 3, i8 5, i8 1, i8 7, i8 1, i8 3, i8 0, i8 0, i8 4, i8 1, i8 5, i8 1, i8 6, i8 9, i8 6, i8 1, i8 3, i8 7, i8 2, i8 7, i8 9, i8 3, i8 3, i8 7, i8 4, i8 2, i8 1, i8 3, i8 7, i8 8, i8 3, i8 4, i8 8, i8 9, i8 4, i8 6, i8 5, i8 3, i8 5, i8 1, i8 9, i8 0, i8 4, i8 7, i8 8, i8 3, i8 6, i8 0, i8 0, i8 0, i8 5, i8 0, i8 3, i8 2, i8 7, i8 0, i8 3, i8 7, i8 8, i8 9, i8 9, i8 6, i8 5, i8 0, i8 6, i8 3, i8 6, i8 8, i8 1, i8 7, i8 8, i8 8, i8 6, i8 3, i8 0, i8 1, i8 2, i8 8, i8 9, i8 8, i8 4, i8 8, i8 7, i8 6, i8 1, i8 7, i8 1, i8 8, i8 5, i8 4, i8 8, i8 7, i8 2, i8 5, i8 4, i8 0, i8 4, i8 1, i8 1, i8 3, i8 0, i8 9, i8 1, i8 3, i8 1, i8 7, i8 0, i8 0, i8 3, i8 6, i8 2, i8 1, i8 8, i8 7, i8 8, i8 1, i8 8, i8 7, i8 0, i8 1, i8 0, i8 6, i8 9, i8 7, i8 4, i8 7, i8 7, i8 8, i8 9, i8 3, i8 6, i8 9, i8 7, i8 9, i8 3, i8 9, i8 5, i8 5, i8 3, i8 0, i8 1, i8 7, i8 6, i8 5, i8 6, i8 6, i8 2, i8 9, i8 0, i8 3, i8 7, i8 7, i8 1, i8 7, i8 5, i8 4, i8 4, i8 5, i8 9, i8 6, i8 4, i8 6, i8 5, i8 6, i8 9, i8 7, i8 9, i8 7, i8 3, i8 2, i8 9, i8 9, i8 5, i8 3, i8 6, i8 1, i8 6, i8 3, i8 6, i8 3, i8 8, i8 9, i8 9, i8 2, i8 5, i8 6, i8 8, i8 1, i8 5, i8 7, i8 8, i8 0, i8 2, i8 0, i8 7, i8 2, i8 7, i8 0, i8 5, i8 5, i8 7, i8 6, i8 0, i8 0, i8 5, i8 2, i8 8, i8 6, i8 5, i8 8, i8 5, i8 5, i8 2, i8 4, i8 4, i8 6, i8 7, i8 4, i8 2, i8 3, i8 4, i8 1, i8 6, i8 2, i8 0, i8 8, i8 9, i8 5, i8 0, i8 5, i8 6, i8 3, i8 2, i8 7, i8 3, i8 1, i8 2, i8 2, i8 8, i8 6, i8 8, i8 2, i8 9, i8 7, i8 8, i8 6, i8 5, i8 6, i8 7, i8 1, i8 4, i8 4, i8 5, i8 6, i8 4, i8 2, i8 1, i8 4, i8 8, i8 5, i8 4, i8 6, i8 5, i8 6, i8 0, i8 4, i8 9, i8 4, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0, i8 0]
@archx_sub_bnd = private unnamed_addr constant [751 x i8] [i8 2, i8 1, i8 8, i8 2, i8 3, i8 6, i8 3, i8 2, i8 7, i8 6, i8 6, i8 7, i8 2, i8 3, i8 1, i8 9, i8 5, i8 8, i8 9, i8 0, i8 2, i8 3, i8 5, i8 2, i8 1, i8 4, i8 3, i8 9, i8 6, i8 7, i8 3, i8 4, i8 5, i8 4, i8 1, i8 6, i8 2, i8 8, i8 2, i8 2, i8 7, i8 7, i8 3, i8 8, i8 3, i8 1, i8 2, i8 6, i8 9, i8 3, i8 1, i8 5, i8 4, i8 5, i8 8, i8 1, i8 3, i8 1, i8 5, i8 8, i8 2, i8 0, i8 1, i8 2, i8 8, i8 5, i8 0, i8 7, i8 9, i8 4, i8 0, i8 4, i8 2, i8 3, i8 8, i8 6, i8 9, i8 4, i8 9, i8 9, i8 7, i8 6, i8 6, i8 8, i8 4, i8 9, i8 6, i8 8, i8 1, i8 9, i8 7, i8 7, i8 4, i8 5, i8 2, i8 6, i8 3, i8 8, i8 0, i8 9, i8 6, i8 3, i8 1, i8 3, i8 9, i8 8, i8 1, i8 5, i8 5, i8 2, i8 7, i8 0, i8 5, i8 5, i8 5, i8 4, i8 4, i8 2, i8 5, i8 7, i8 5, i8 6, i8 5, i8 9, i8 9, i8 5, i8 5, i8 7, i8 2, i8 0, i8 3, i8 8, i8 2, i8 6, i8 5, i8 2, i8 9, i8 7, i8 8, i8 5, i8 8, i8 8, i8 3, i8 3, i8 6, i8 8, i8 9, i8 8, i8 0, i8 5, i8 3, i8 2, i8 8, i8 6, i8 6, i8 7, i8 9, i8 4, i8 8, i8 4, i8 3, i8 2, i8 7, i8 6, i8 8, i8 1, i8 0, i8 1, i8 9, i8 8, i8 3, i8 2, i8 4, i8 0, i8 8, i8 2, i8 3, i8 7, i8 3, i8 9, i8 3, i8 2, i8 6, i8 3, i8 6, i8 9, i8 7, i8 8, i8 1, i8 8, i8 8, i8 3, i8 5, i8 6, i8 3, i8 2, i8 6, i8 2, i8 1, i8 9, i8 4, i8 2, i8 5, i8 9, i8 3, i8 2, i8 6, i8 4, i8 6, i8 1, i8 9, i8 5, i8 6, i8 8, i8 3, i8 1, i8 1, i8 7, i8 1, i8 9, i8 3, i8 5, i8 6, i8 7, i8 8, i8 4, i8 0, i8 9, i8 4, i8 8, i8 0, i8 3, i8 5, i8 7, i8 5, i8 0, i8 0, i8 3, i8 5, i8 0, i8 0, i8 3, i8 0, i8 4, i8 8, i8 1, i8 9, i8 2, i8 7, i8 6, i8 4, i8 4, i8 1, i8 9, i8 1, i8 6, i8 4, i8 0, i8 8, i8 6, i8 9, i8 5, i8 1, i8 2, i8 6, i8 1, i8 4, i8 0, i8 6, i8 8, i8 7, i8 6, i8 6, i8 6, i8 7, i8 3, i8 2, i8 2, i8 4, i8 3, i8 1, i8 1, i8 6, i8 6, i8 6, i8 1, i8 5, i8 8, i8 5, i8 4, i8 7, i8 3, i8 5, i8 5, i8 3, i8 5, i8 0, i8 4, i8 3, i8 1, i8 5, i8 9, i8 8, i8 6, i8 9, i8 0, i8 0, i8 6, i8 3, i8 7, i8 6, i8 4, i8 2, i8 3, i8 6, i8 7, i8 1, i8 0, i8 4, i8 7, i8 6, i8 0, i8 5, i8 7, i8 7, i8 5, i8 0, i8 3, i8 9, i8 1, i8 6, i8 7, i8 7, i8 6, i8 9, i8 7, i8 0, i8 0, i8 9, i8 3, i8 3, i8 6, i8 3, i8 7, i8 0, i8 5, i8 4, i8 3, i8 9, i8 3, i8 7, i8 5, i8 8, i8 7, i8 3, i8 2, i8 6, i8 2, i8 2, i8 6, i8 6, i8 1, i8 8, i8 2, i8 8, i8 0, i8 2, i8 0, i8 4, i8 5, i8 4, i8 0, i8 7, i8 4, i8 9, i8 9, i8 5, i8 6, i8 9, i8 0, i8 7, i8 7, i8 9, i8 9, i8 9, i8 4, i8 5, i8 8, i8 4, i8 6, i8 0, i8 0, i8 4, i8 7, i8 3, i8 6, i8 5, i8 0, i8 0, i8 2, i8 2, i8 7, i8 2, i8 8, i8 2, i8 7, i8 2, i8 5, i8 6, i8 4, i8 6, i8 6, i8 7, i8 2, i8 2, i8 6, i8 4, i8 7, i8 5, i8 9, i8 7, i8 5, i8 3, i8 6, i8 2, i8 7, i8 9, i8 5, i8 6, i8 4, i8 2, i8 1, i8 3, i8 5, i8 5, i8 1, i8 0, i8 8, i8 7, i8 9, i8 1, i8 5, i8 3, i8 9, i8 0, i8 4, i8 8, i8 3, i8 3, i8 4, i8 3, i8 8, i8 7, i8 2, i8 9, i8 2, i8 3, i8 3, i8 1, i8 5, i8 5, i8 8, i8 5, i8 5, i8 9, i8 7, i8 2, i8 8, i8 2, i8 9, i8 1, i8 1, i8 3, i8 6, i8 0, i8 7, i8 3, i8 0, i8 9, i8 9, i8 6, i8 2, i8 9, i8 6, i8 7, i8 5, i8 8, i8 5, i8 1, i8 0, i8 0, i8 7, i8 5, i8 7, i8 0, i8 8, i8 4, i8 8, i8 5, i8 6, i8 3, i8 6, i8 8, i8 9, i8 6, i8 6, i8 3, i8 2, i8 6, i8 5, i8 6, i8 3, i8 9, i8 1, i8 2, i8 9, i8 4, i8 2, i8 8, i8 7, i8 6, i8 7, i8 5, i8 4, i8 0, i8 7, i8 3, i8 9, i8 1, i8 3, i8 0, i8 0, i8 5, i8 2, i8 5, i8 1, i8 6, i8 3, i8 5, i8 6, i8 3, i8 9, i8 9, i8 4, i8 8, i8 2, i8 0, i8 8, i8 1, i8 3, i8 9, i8 5, i8 3, i8 4, i8 4, i8 8, i8 1, i8 5, i8 0, i8 1, i8 9, i8 4, i8 4, i8 2, i8 9, i8 3, i8 8, i8 5, i8 8, i8 0, i8 9, i8 2, i8 2, i8 9, i8 3, i8 6, i8 2, i8 2, i8 0, i8 7, i8 5, i8 5, i8 1, i8 5, i8 9, i8 5, i8 6, i8 5, i8 3, i8 0, i8 5, i8 1, i8 3, i8 6, i8 0, i8 9, i8 3, i8 9, i8 0, i8 9, i8 3, i8 5, i8 0, i8 0, i8 8, i8 9, i8 3, i8 7, i8 8, i8 3, i8 9, i8 9, i8 1, i8 8, i8 9, i8 8, i8 9, i8 6, i8 9, i8 7, i8 7, i8 1, i8 5, i8 5, i8 3, i8 8, i8 2, i8 3, i8 3, i8 6, i8 4, i8 5, i8 6, i8 8, i8 8, i8 5, i8 8, i8 2, i8 2, i8 7, i8 7, i8 4, i8 3, i8 2, i8 8, i8 2, i8 8, i8 9, i8 8, i8 9, i8 8, i8 1, i8 6, i8 9, i8 9, i8 7, i8 1, i8 8, i8 0, i8 8, i8 1, i8 8, i8 1, i8 9, i8 9, i8 4, i8 6, i8 2, i8 3, i8 9, i8 5, i8 7, i8 3, i8 4, i8 0, i8 1, i8 5, i8 3, i8 6, i8 3, i8 5, i8 7, i8 7, i8 3, i8 3, i8 0, i8 5, i8 2, i8 1, i8 4, i8 8, i8 2, i8 9, i8 7, i8 2, i8 1, i8 2, i8 2, i8 8, i8 3, i8 2, i8 6, i8 1, i8 7, i8 0, i8 3, i8 1, i8 0, i8 9, i8 9, i8 2, i8 5, i8 2, i8 8, i8 1, i8 6, i8 8, i8 6, i8 0, i8 1, i8 1, i8 4, i8 3, i8 4, i8 6, i8 9, i8 3, i8 4, i8 8, i8 2, i8 8, i8 8, i8 0, i8 2, i8 7, i8 2, i8 3, i8 2, i8 6, i8 0, i8 2, i8 9, i8 2, i8 2, i8 8, i8 2, i8 3, i8 0, i8 7, i8 4, i8 2]

define private fastcc i64 @archx_fmt_float_buf(double %x, ptr %buf) nounwind {
entry:
  ; AX-069: CPython `repr(float)` contract. Special values are spelled exactly as Python does
  ; (`nan`, `inf`, `-inf`; never the CRT's `-nan(ind)`), finite values use the shortest of
  ; %.1g .. %.17g that round-trips through strtod (minimal significant digits, so 5e-324 is
  ; not printed as 4.94065645841247e-324), and notation is normalized to Python's rule:
  ; scientific when the decimal exponent is < -4 or >= 16, fixed otherwise, with `.0` appended
  ; to integral fixed values. No fast-math flags are involved anywhere.
  %bits = bitcast double %x to i64
  %ab = and i64 %bits, 9223372036854775807
  %isnan = icmp ugt i64 %ab, 9218868437227405312
  br i1 %isnan, label %isnan_case, label %chk_inf
isnan_case:
  %fn0 = getelementptr inbounds i8, ptr %buf, i64 0
  store i8 110, ptr %fn0, align 1
  %fn1 = getelementptr inbounds i8, ptr %buf, i64 1
  store i8 97, ptr %fn1, align 1
  %fn2 = getelementptr inbounds i8, ptr %buf, i64 2
  store i8 110, ptr %fn2, align 1
  %fn3 = getelementptr inbounds i8, ptr %buf, i64 3
  store i8 0, ptr %fn3, align 1
  ret i64 3
chk_inf:
  %isinf = icmp eq i64 %ab, 9218868437227405312
  br i1 %isinf, label %inf_case, label %chk_sub
chk_sub:
  ; E1: subnormal fast path. MSVC's CRT flushes subnormal doubles to zero inside
  ; sprintf/strtod, so the %.*g round-trip search in %fmt can never succeed for a subnormal
  ; (it degenerates to "0.0"). Detect exponent-field == 0 with a nonzero mantissa and spell
  ; the exact CPython repr from the IEEE-754 bits with pure integer arithmetic instead.
  %sub_expf = lshr i64 %ab, 52
  %sub_mantv = and i64 %ab, 4503599627370495
  %sub_zexp = icmp eq i64 %sub_expf, 0
  %sub_zmant = icmp ne i64 %sub_mantv, 0
  %sub_issub = and i1 %sub_zexp, %sub_zmant
  br i1 %sub_issub, label %subnormal, label %fmt
inf_case:
  %neg = icmp slt i64 %bits, 0
  br i1 %neg, label %neg_inf, label %pos_inf
pos_inf:
  %fp0 = getelementptr inbounds i8, ptr %buf, i64 0
  store i8 105, ptr %fp0, align 1
  %fp1 = getelementptr inbounds i8, ptr %buf, i64 1
  store i8 110, ptr %fp1, align 1
  %fp2 = getelementptr inbounds i8, ptr %buf, i64 2
  store i8 102, ptr %fp2, align 1
  %fp3 = getelementptr inbounds i8, ptr %buf, i64 3
  store i8 0, ptr %fp3, align 1
  ret i64 3
neg_inf:
  %fi0 = getelementptr inbounds i8, ptr %buf, i64 0
  store i8 45, ptr %fi0, align 1
  %fi1 = getelementptr inbounds i8, ptr %buf, i64 1
  store i8 105, ptr %fi1, align 1
  %fi2 = getelementptr inbounds i8, ptr %buf, i64 2
  store i8 110, ptr %fi2, align 1
  %fi3 = getelementptr inbounds i8, ptr %buf, i64 3
  store i8 102, ptr %fi3, align 1
  %fi4 = getelementptr inbounds i8, ptr %buf, i64 4
  store i8 0, ptr %fi4, align 1
  ret i64 4
subnormal:
  ; x = M * 2^-1074 = M * 5^1074 * 10^-1074, so the exact decimal expansion of the subnormal
  ; is the decimal product N = M * 5^1074 shifted 1074 places. Compute N's digits with
  ; schoolbook multiplication over the constant digit table @archx_sub_c5, then emit the
  ; shortest k-significant-digit prefix (k = 1..17, decimal round-half-even) whose decimal
  ; rounds back to x. The round-trip test |d*10^(D-k) - N| <= (5^1074 - 1)/2 is an exact
  ; integer comparison against the constant @archx_sub_bnd; a tie is impossible because
  ; 5^1074 is odd. Subnormal decimal exponents are always < -4, so CPython always spells
  ; scientific notation `d.ddd...e-E` (E in [307, 324], always 3 digits). No floating
  ; point, sprintf, or strtod is involved, so the result is identical on every CRT.
  %sub_M = and i64 %ab, 4503599627370495
  %sub_dig = alloca [770 x i8], align 8
  %sub_delta = alloca [770 x i8], align 8
  %sub_d = alloca [17 x i8], align 8
  %sub_carry = alloca i64, align 8
  %sub_i = alloca i64, align 8
  %sub_D = alloca i64, align 8
  %sub_E = alloca i64, align 8
  %sub_k = alloca i64, align 8
  %sub_j = alloca i64, align 8
  %sub_lowernz = alloca i1, align 1
  %sub_carryflag = alloca i1, align 1
  %sub_hi_nz = alloca i1, align 1
  %sub_gt = alloca i1, align 1
  %sub_eq = alloca i1, align 1
  %sub_outi = alloca i64, align 8
  ; zero the delta scratch: positions >= dlen are loaded (then masked to zero by the select
  ; in cbody) but never written on the round-down path, so initialize to avoid reading
  ; uninitialized stack memory
  store i64 0, ptr %sub_j, align 8
  br label %zdelta_loop
zdelta_loop:
  %sub_zv = load i64, ptr %sub_j, align 8
  %sub_zmore = icmp slt i64 %sub_zv, 770
  br i1 %sub_zmore, label %zdelta_body, label %zdelta_done
zdelta_body:
  %sub_zp = getelementptr inbounds i8, ptr %sub_delta, i64 %sub_zv
  store i8 0, ptr %sub_zp, align 1
  %sub_zv1 = add i64 %sub_zv, 1
  store i64 %sub_zv1, ptr %sub_j, align 8
  br label %zdelta_loop
zdelta_done:
  ; N = M * 5^1074, decimal digits least-significant-first (product has at most 766 digits)
  store i64 0, ptr %sub_carry, align 8
  store i64 0, ptr %sub_i, align 8
  br label %mul_loop
mul_loop:
  %sub_iv = load i64, ptr %sub_i, align 8
  %sub_cptr = getelementptr inbounds i8, ptr @archx_sub_c5, i64 %sub_iv
  %sub_cv = load i8, ptr %sub_cptr, align 1
  %sub_cvz = zext i8 %sub_cv to i64
  %sub_v = mul i64 %sub_cvz, %sub_M
  %sub_carryv = load i64, ptr %sub_carry, align 8
  %sub_vsum = add i64 %sub_v, %sub_carryv
  %sub_nd = urem i64 %sub_vsum, 10
  %sub_nd8 = trunc i64 %sub_nd to i8
  %sub_dp = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_iv
  store i8 %sub_nd8, ptr %sub_dp, align 1
  %sub_cd = udiv i64 %sub_vsum, 10
  store i64 %sub_cd, ptr %sub_carry, align 8
  %sub_iv1 = add i64 %sub_iv, 1
  store i64 %sub_iv1, ptr %sub_i, align 8
  %sub_iv2 = load i64, ptr %sub_i, align 8
  %sub_more = icmp slt i64 %sub_iv2, 770
  br i1 %sub_more, label %mul_loop, label %mul_done
mul_done:
  ; D = number of decimal digits of N (N >= 5^1074, so D >= 751)
  store i64 0, ptr %sub_D, align 8
  store i64 769, ptr %sub_i, align 8
  br label %dscan
dscan:
  %sub_dv = load i64, ptr %sub_i, align 8
  %sub_dchk = icmp sge i64 %sub_dv, 0
  br i1 %sub_dchk, label %dbody, label %ddone
dbody:
  %sub_dcp = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_dv
  %sub_ddig = load i8, ptr %sub_dcp, align 1
  %sub_dnz = icmp ne i8 %sub_ddig, 0
  br i1 %sub_dnz, label %dfound, label %dnext
dfound:
  %sub_dD = add i64 %sub_dv, 1
  store i64 %sub_dD, ptr %sub_D, align 8
  br label %ddone
dnext:
  %sub_dv1 = sub i64 %sub_dv, 1
  store i64 %sub_dv1, ptr %sub_i, align 8
  br label %dscan
ddone:
  %sub_Dv = load i64, ptr %sub_D, align 8
  %sub_Eval = sub i64 %sub_Dv, 1075
  store i64 %sub_Eval, ptr %sub_E, align 8
  ; shortest round-tripping k-significant-digit prefix, k = 1..17
  store i64 1, ptr %sub_k, align 8
  br label %kloop
kloop:
  %sub_kval = load i64, ptr %sub_k, align 8
  store i1 false, ptr %sub_carryflag, align 1
  ; Q = top k digits of N, most-significant-first, into %sub_d
  store i64 0, ptr %sub_j, align 8
  br label %qload
qload:
  %sub_jv = load i64, ptr %sub_j, align 8
  %sub_qmore = icmp slt i64 %sub_jv, %sub_kval
  br i1 %sub_qmore, label %qbody, label %qdone
qbody:
  %sub_qsrc = sub i64 %sub_Dv, %sub_jv
  %sub_qsrc1 = sub i64 %sub_qsrc, 1
  %sub_qp = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_qsrc1
  %sub_qch = load i8, ptr %sub_qp, align 1
  %sub_qdp = getelementptr inbounds i8, ptr %sub_d, i64 %sub_jv
  store i8 %sub_qch, ptr %sub_qdp, align 1
  %sub_jv1 = add i64 %sub_jv, 1
  store i64 %sub_jv1, ptr %sub_j, align 8
  br label %qload
qdone:
  ; round-half-even on the first dropped digit t = dig[D-k-1] and the digits below it
  %sub_tidx = sub i64 %sub_Dv, %sub_kval
  %sub_tidx1 = sub i64 %sub_tidx, 1
  %sub_tp = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_tidx1
  %sub_t = load i8, ptr %sub_tp, align 1
  %sub_tgt5 = icmp sgt i8 %sub_t, 5
  %sub_teq5 = icmp eq i8 %sub_t, 5
  store i1 false, ptr %sub_lowernz, align 1
  store i64 0, ptr %sub_j, align 8
  br label %lowerloop
lowerloop:
  %sub_lv = load i64, ptr %sub_j, align 8
  %sub_lmore = icmp slt i64 %sub_lv, %sub_tidx1
  br i1 %sub_lmore, label %lbody, label %ldone
lbody:
  %sub_lp = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_lv
  %sub_lch = load i8, ptr %sub_lp, align 1
  %sub_lnz = icmp ne i8 %sub_lch, 0
  %sub_old = load i1, ptr %sub_lowernz, align 1
  %sub_lnew = or i1 %sub_old, %sub_lnz
  store i1 %sub_lnew, ptr %sub_lowernz, align 1
  %sub_lv1 = add i64 %sub_lv, 1
  store i64 %sub_lv1, ptr %sub_j, align 8
  br label %lowerloop
ldone:
  %sub_klast = sub i64 %sub_kval, 1
  %sub_dlastp = getelementptr inbounds i8, ptr %sub_d, i64 %sub_klast
  %sub_dlast = load i8, ptr %sub_dlastp, align 1
  %sub_dodd = and i8 %sub_dlast, 1
  %sub_doddz = icmp ne i8 %sub_dodd, 0
  %sub_lnzd = load i1, ptr %sub_lowernz, align 1
  %sub_lodd = or i1 %sub_lnzd, %sub_doddz
  %sub_cond5 = and i1 %sub_teq5, %sub_lodd
  %sub_roundup = or i1 %sub_tgt5, %sub_cond5
  br i1 %sub_roundup, label %rup, label %rup_done
rup:
  ; d = Q + 1, added at the least-significant end, carry propagated toward the front
  store i64 1, ptr %sub_carry, align 8
  store i64 %sub_klast, ptr %sub_j, align 8
  br label %add1loop
add1loop:
  %sub_av = load i64, ptr %sub_j, align 8
  %sub_amore = icmp sge i64 %sub_av, 0
  br i1 %sub_amore, label %abody, label %adone
abody:
  %sub_adp = getelementptr inbounds i8, ptr %sub_d, i64 %sub_av
  %sub_ad = load i8, ptr %sub_adp, align 1
  %sub_az = zext i8 %sub_ad to i64
  %sub_ac = load i64, ptr %sub_carry, align 8
  %sub_asum = add i64 %sub_az, %sub_ac
  %sub_adig = urem i64 %sub_asum, 10
  %sub_adig8 = trunc i64 %sub_adig to i8
  store i8 %sub_adig8, ptr %sub_adp, align 1
  %sub_acarry = udiv i64 %sub_asum, 10
  store i64 %sub_acarry, ptr %sub_carry, align 8
  %sub_av1 = sub i64 %sub_av, 1
  store i64 %sub_av1, ptr %sub_j, align 8
  br label %add1loop
adone:
  %sub_cfv = load i64, ptr %sub_carry, align 8
  %sub_cfnz = icmp ne i64 %sub_cfv, 0
  store i1 %sub_cfnz, ptr %sub_carryflag, align 1
  br i1 %sub_cfnz, label %cf_set, label %rup_done
cf_set:
  ; Q was all 9s: d = 10^k, spelled as 1 followed by k-1 zeros with exponent + 1
  store i8 1, ptr %sub_d, align 1
  store i64 1, ptr %sub_j, align 8
  br label %cf_zeros
cf_zeros:
  %sub_cfzv = load i64, ptr %sub_j, align 8
  %sub_cfzmore = icmp slt i64 %sub_cfzv, %sub_kval
  br i1 %sub_cfzmore, label %zbody, label %rup_done
zbody:
  %sub_cfzp = getelementptr inbounds i8, ptr %sub_d, i64 %sub_cfzv
  store i8 0, ptr %sub_cfzp, align 1
  %sub_cfzv1 = add i64 %sub_cfzv, 1
  store i64 %sub_cfzv1, ptr %sub_j, align 8
  br label %cf_zeros
rup_done:
  ; |d*10^(D-k) - N| digits, least-significant-first. Round-up: 10^(D-k) - tail (9's
  ; complement + 1); round-down: the dropped tail itself.
  br i1 %sub_roundup, label %delta_rup, label %delta_tail
delta_rup:
  store i64 0, ptr %sub_j, align 8
  br label %comp9loop
comp9loop:
  %sub_cv2 = load i64, ptr %sub_j, align 8
  %sub_c9more = icmp slt i64 %sub_cv2, %sub_tidx
  br i1 %sub_c9more, label %c9body, label %cadd1
c9body:
  %sub_cp2 = getelementptr inbounds i8, ptr %sub_dig, i64 %sub_cv2
  %sub_cch2 = load i8, ptr %sub_cp2, align 1
  %sub_c9 = sub i8 9, %sub_cch2
  %sub_cdp2 = getelementptr inbounds i8, ptr %sub_delta, i64 %sub_cv2
  store i8 %sub_c9, ptr %sub_cdp2, align 1
  %sub_cv3 = add i64 %sub_cv2, 1
  store i64 %sub_cv3, ptr %sub_j, align 8
  br label %comp9loop
cadd1:
  store i64 1, ptr %sub_carry, align 8
  store i64 0, ptr %sub_j, align 8
  br label %addc1loop
addc1loop:
  %sub_av2 = load i64, ptr %sub_j, align 8
  %sub_amore2 = icmp slt i64 %sub_av2, %sub_tidx
  br i1 %sub_amore2, label %abody2, label %delta_done
abody2:
  %sub_adp2 = getelementptr inbounds i8, ptr %sub_delta, i64 %sub_av2
  %sub_ad2 = load i8, ptr %sub_adp2, align 1
  %sub_az2 = zext i8 %sub_ad2 to i64
  %sub_ac2 = load i64, ptr %sub_carry, align 8
  %sub_asum2 = add i64 %sub_az2, %sub_ac2
  %sub_adig2 = urem i64 %sub_asum2, 10
  %sub_adig82 = trunc i64 %sub_adig2 to i8
  store i8 %sub_adig82, ptr %sub_adp2, align 1
  %sub_acarry2 = udiv i64 %sub_asum2, 10
  store i64 %sub_acarry2, ptr %sub_carry, align 8
  %sub_av3 = add i64 %sub_av2, 1
  store i64 %sub_av3, ptr %sub_j, align 8
  br label %addc1loop
delta_done:
  br label %delta_cmp
delta_tail:
  br label %delta_cmp
delta_cmp:
  ; exact integer comparison of |d*10^(D-k) - N| (length D-k) against (5^1074-1)/2
  %sub_dlen = sub i64 %sub_Dv, %sub_kval
  %sub_delta_src = select i1 %sub_roundup, ptr %sub_delta, ptr %sub_dig
  store i1 false, ptr %sub_hi_nz, align 1
  %sub_big = icmp sgt i64 %sub_dlen, 751
  br i1 %sub_big, label %scan_hi, label %cmp_main
scan_hi:
  ; digits above index 750 decide outright: any nonzero makes |delta| >= 10^751 > bound
  %sub_dlen1 = sub i64 %sub_dlen, 1
  store i64 %sub_dlen1, ptr %sub_j, align 8
  br label %hiloop
hiloop:
  %sub_hv = load i64, ptr %sub_j, align 8
  %sub_hmore = icmp sge i64 %sub_hv, 751
  br i1 %sub_hmore, label %hibody, label %cmp_main
hibody:
  %sub_hp = getelementptr inbounds i8, ptr %sub_delta_src, i64 %sub_hv
  %sub_hch = load i8, ptr %sub_hp, align 1
  %sub_hnz = icmp ne i8 %sub_hch, 0
  %sub_hold = load i1, ptr %sub_hi_nz, align 1
  %sub_hnew = or i1 %sub_hold, %sub_hnz
  store i1 %sub_hnew, ptr %sub_hi_nz, align 1
  %sub_hv1 = sub i64 %sub_hv, 1
  store i64 %sub_hv1, ptr %sub_j, align 8
  br label %hiloop
cmp_main:
  %sub_hnzv = load i1, ptr %sub_hi_nz, align 1
  br i1 %sub_hnzv, label %cmp_gt_done, label %cmp_loop
cmp_loop:
  store i64 750, ptr %sub_j, align 8
  store i1 true, ptr %sub_gt, align 1
  store i1 true, ptr %sub_eq, align 1
  br label %cmploop
cmploop:
  %sub_cmpc = load i64, ptr %sub_j, align 8
  %sub_cmore = icmp sge i64 %sub_cmpc, 0
  br i1 %sub_cmore, label %cbody, label %cmp_done
cbody:
  %sub_cp = getelementptr inbounds i8, ptr %sub_delta_src, i64 %sub_cmpc
  %sub_cch_raw = load i8, ptr %sub_cp, align 1
  %sub_inrange = icmp slt i64 %sub_cmpc, %sub_dlen
  %sub_cch = select i1 %sub_inrange, i8 %sub_cch_raw, i8 0
  %sub_bp = getelementptr inbounds i8, ptr @archx_sub_bnd, i64 %sub_cmpc
  %sub_bch = load i8, ptr %sub_bp, align 1
  %sub_cne = icmp ne i8 %sub_cch, %sub_bch
  br i1 %sub_cne, label %cne_body, label %cnext
cne_body:
  %sub_cgt = icmp sgt i8 %sub_cch, %sub_bch
  store i1 %sub_cgt, ptr %sub_gt, align 1
  store i1 false, ptr %sub_eq, align 1
  br label %cmp_done
cnext:
  %sub_cmpc1 = sub i64 %sub_cmpc, 1
  store i64 %sub_cmpc1, ptr %sub_j, align 8
  br label %cmploop
cmp_done:
  ; round-trip iff not (gt and not eq) and not hi_nz
  %sub_gt_v = load i1, ptr %sub_gt, align 1
  %sub_eq_v = load i1, ptr %sub_eq, align 1
  %sub_noteq = xor i1 %sub_eq_v, true
  %sub_no_rt = and i1 %sub_gt_v, %sub_noteq
  %sub_no_rt2 = or i1 %sub_no_rt, %sub_hnzv
  br i1 %sub_no_rt, label %knext, label %emit
cmp_gt_done:
  br label %knext
knext:
  %sub_kv1 = add i64 %sub_kval, 1
  store i64 %sub_kv1, ptr %sub_k, align 8
  %sub_kv2 = load i64, ptr %sub_k, align 8
  %sub_kmore = icmp sle i64 %sub_kv2, 17
  br i1 %sub_kmore, label %kloop, label %kfallback
kfallback:
  ; the correctly-rounded 17-digit decimal always round-trips, so this is unreachable
  br label %emit
emit:
  %sub_Ekv = load i64, ptr %sub_E, align 8
  %sub_Ekv1 = add i64 %sub_Ekv, 1
  %sub_cfv2 = load i1, ptr %sub_carryflag, align 1
  %sub_Ek = select i1 %sub_cfv2, i64 %sub_Ekv1, i64 %sub_Ekv
  store i64 0, ptr %sub_outi, align 8
  %sub_sgn = icmp slt i64 %bits, 0
  br i1 %sub_sgn, label %em_sign, label %em_digits
em_sign:
  %sub_sp = getelementptr inbounds i8, ptr %buf, i64 0
  store i8 45, ptr %sub_sp, align 1
  store i64 1, ptr %sub_outi, align 8
  br label %em_digits
em_digits:
  %sub_dp0 = getelementptr inbounds i8, ptr %sub_d, i64 0
  %sub_d0 = load i8, ptr %sub_dp0, align 1
  %sub_d0c = add i8 %sub_d0, 48
  %sub_op0 = load i64, ptr %sub_outi, align 8
  %sub_opp0 = getelementptr inbounds i8, ptr %buf, i64 %sub_op0
  store i8 %sub_d0c, ptr %sub_opp0, align 1
  %sub_opi1 = add i64 %sub_op0, 1
  store i64 %sub_opi1, ptr %sub_outi, align 8
  %sub_kgt1 = icmp sgt i64 %sub_kval, 1
  br i1 %sub_kgt1, label %em_dot, label %em_exp
em_dot:
  %sub_opd = load i64, ptr %sub_outi, align 8
  %sub_dotp = getelementptr inbounds i8, ptr %buf, i64 %sub_opd
  store i8 46, ptr %sub_dotp, align 1
  %sub_opi2 = add i64 %sub_opd, 1
  store i64 %sub_opi2, ptr %sub_outi, align 8
  store i64 1, ptr %sub_j, align 8
  br label %em_dloop
em_dloop:
  %sub_edv = load i64, ptr %sub_j, align 8
  %sub_edmore = icmp slt i64 %sub_edv, %sub_kval
  br i1 %sub_edmore, label %edbody, label %em_exp
edbody:
  %sub_edp = getelementptr inbounds i8, ptr %sub_d, i64 %sub_edv
  %sub_edch = load i8, ptr %sub_edp, align 1
  %sub_edchc = add i8 %sub_edch, 48
  %sub_edoi = load i64, ptr %sub_outi, align 8
  %sub_edop = getelementptr inbounds i8, ptr %buf, i64 %sub_edoi
  store i8 %sub_edchc, ptr %sub_edop, align 1
  %sub_edoi1 = add i64 %sub_edoi, 1
  store i64 %sub_edoi1, ptr %sub_outi, align 8
  %sub_edv1 = add i64 %sub_edv, 1
  store i64 %sub_edv1, ptr %sub_j, align 8
  br label %em_dloop
em_exp:
  %sub_ope = load i64, ptr %sub_outi, align 8
  %sub_ep1 = getelementptr inbounds i8, ptr %buf, i64 %sub_ope
  store i8 101, ptr %sub_ep1, align 1
  %sub_ope1 = add i64 %sub_ope, 1
  store i64 %sub_ope1, ptr %sub_outi, align 8
  %sub_ope2 = load i64, ptr %sub_outi, align 8
  %sub_ep2 = getelementptr inbounds i8, ptr %buf, i64 %sub_ope2
  store i8 45, ptr %sub_ep2, align 1
  %sub_ope2a = add i64 %sub_ope2, 1
  store i64 %sub_ope2a, ptr %sub_outi, align 8
  ; abs(Ek) in [307, 324]: always exactly 3 exponent digits
  %sub_abE = sub i64 0, %sub_Ek
  %sub_x1 = udiv i64 %sub_abE, 100
  %sub_x1c = add i64 %sub_x1, 48
  %sub_x1t = trunc i64 %sub_x1c to i8
  %sub_x2 = udiv i64 %sub_abE, 10
  %sub_x2m = urem i64 %sub_x2, 10
  %sub_x2c = add i64 %sub_x2m, 48
  %sub_x2t = trunc i64 %sub_x2c to i8
  %sub_x3 = urem i64 %sub_abE, 10
  %sub_x3c = add i64 %sub_x3, 48
  %sub_x3t = trunc i64 %sub_x3c to i8
  %sub_ox = load i64, ptr %sub_outi, align 8
  %sub_oxp = getelementptr inbounds i8, ptr %buf, i64 %sub_ox
  store i8 %sub_x1t, ptr %sub_oxp, align 1
  %sub_ox1 = add i64 %sub_ox, 1
  store i64 %sub_ox1, ptr %sub_outi, align 8
  %sub_ox2 = load i64, ptr %sub_outi, align 8
  %sub_oxp2 = getelementptr inbounds i8, ptr %buf, i64 %sub_ox2
  store i8 %sub_x2t, ptr %sub_oxp2, align 1
  %sub_ox2a = add i64 %sub_ox2, 1
  store i64 %sub_ox2a, ptr %sub_outi, align 8
  %sub_ox3 = load i64, ptr %sub_outi, align 8
  %sub_oxp3 = getelementptr inbounds i8, ptr %buf, i64 %sub_ox3
  store i8 %sub_x3t, ptr %sub_oxp3, align 1
  %sub_ox3a = add i64 %sub_ox3, 1
  store i64 %sub_ox3a, ptr %sub_outi, align 8
  %sub_olen = load i64, ptr %sub_outi, align 8
  %sub_np = getelementptr inbounds i8, ptr %buf, i64 %sub_olen
  store i8 0, ptr %sub_np, align 1
  ret i64 %sub_olen
fmt:
  %tmp = alloca [64 x i8], align 8
  %digs = alloca [32 x i8], align 8
  %i = alloca i64, align 8
  %fe = alloca i1, align 1
  %eidx = alloca i64, align 8
  %expv = alloca i64, align 8
  %dcount = alloca i64, align 8
  %outi = alloca i64, align 8
  %j = alloca i64, align 8
  %ghigh = alloca i64, align 8
  ; AX-069: binary-search the minimal significant-digit precision in 1..17 whose
  ; printf("%.*g") output parses back to the same double. Round-trip success is monotone in
  ; precision, so this needs ~5 conversions instead of up to 17, while still finding short
  ; spellings such as `5e-324` (which %.15g would render with 15 digits).
  store i64 1, ptr %i, align 8
  store i64 17, ptr %ghigh, align 8
  br label %gloop
gloop:
  %glo = load i64, ptr %i, align 8
  %ghi = load i64, ptr %ghigh, align 8
  %gless = icmp slt i64 %glo, %ghi
  br i1 %gless, label %gbody, label %gdone
gbody:
  %gsum = add i64 %glo, %ghi
  %gmid = lshr i64 %gsum, 1
  %gp32 = trunc i64 %gmid to i32
  %gn = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.gprec, i32 %gp32, double %x)
  %gb = call double @strtod(ptr nonnull %buf, ptr null)
  %geq = fcmp oeq double %gb, %x
  br i1 %geq, label %gok, label %gbad
gok:
  store i64 %gmid, ptr %ghigh, align 8
  br label %gloop
gbad:
  %gmid1 = add i64 %gmid, 1
  store i64 %gmid1, ptr %i, align 8
  br label %gloop
gdone:
  %gp = load i64, ptr %i, align 8
  %gp32f = trunc i64 %gp to i32
  %gnf = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.gprec, i32 %gp32f, double %x)
  %n = sext i32 %gnf to i64
  ; Scan for an exponent marker (e/E), remembering its position.
  store i64 0, ptr %i, align 8
  store i1 false, ptr %fe, align 1
  store i64 0, ptr %eidx, align 8
  br label %scan_e
scan_e:
  %iv = load i64, ptr %i, align 8
  %more = icmp slt i64 %iv, %n
  br i1 %more, label %scan_e_body, label %chk_dot
scan_e_body:
  %cp = getelementptr inbounds i8, ptr %buf, i64 %iv
  %ch = load i8, ptr %cp, align 1
  %is_e = icmp eq i8 %ch, 101
  %is_E = icmp eq i8 %ch, 69
  %is_either = or i1 %is_e, %is_E
  %old = load i1, ptr %fe, align 1
  %oldnot = xor i1 %old, true
  %first = and i1 %oldnot, %is_either
  %oldidx = load i64, ptr %eidx, align 8
  %newidx = select i1 %first, i64 %iv, i64 %oldidx
  store i64 %newidx, ptr %eidx, align 8
  %new = or i1 %old, %is_either
  store i1 %new, ptr %fe, align 1
  %iv1 = add nuw nsw i64 %iv, 1 ; archx.proof kind=range value=%iv1 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  store i64 %iv1, ptr %i, align 8
  br label %scan_e
chk_dot:
  %has_e = load i1, ptr %fe, align 1
  br i1 %has_e, label %sci_parse, label %dot_scan_init
dot_scan_init:
  store i64 0, ptr %i, align 8
  store i1 false, ptr %fe, align 1
  br label %scan_dot
scan_dot:
  %dv = load i64, ptr %i, align 8
  %dmore = icmp slt i64 %dv, %n
  br i1 %dmore, label %scan_dot_body, label %dot_done
scan_dot_body:
  %dcp = getelementptr inbounds i8, ptr %buf, i64 %dv
  %dch = load i8, ptr %dcp, align 1
  %isdot = icmp eq i8 %dch, 46
  %dold = load i1, ptr %fe, align 1
  %dnew = or i1 %dold, %isdot
  store i1 %dnew, ptr %fe, align 1
  %dv1 = add nuw nsw i64 %dv, 1 ; archx.proof kind=range value=%dv1 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  store i64 %dv1, ptr %i, align 8
  br label %scan_dot
dot_done:
  %has_dot = load i1, ptr %fe, align 1
  br i1 %has_dot, label %ret_orig, label %maybe_sci
maybe_sci:
  ; Fixed notation from %g; Python only differs when the decimal exponent is >= 16, which
  ; with <=17 significant digits means a pure 17+ digit integer string.
  %ch0 = load i8, ptr %buf, align 1
  %is_neg_char = icmp eq i8 %ch0, 45
  %sign_len = select i1 %is_neg_char, i64 1, i64 0
  %digits = sub i64 %n, %sign_len
  %sci_needed = icmp sge i64 %digits, 17
  br i1 %sci_needed, label %sci, label %append_dot0
sci:
  %hassign = icmp ne i64 %sign_len, 0
  br i1 %hassign, label %sci_sign, label %sci_first
sci_sign:
  store i8 45, ptr %tmp, align 1
  br label %sci_first
sci_first:
  %fsrc = getelementptr inbounds i8, ptr %buf, i64 %sign_len
  %fch = load i8, ptr %fsrc, align 1
  %fdst = getelementptr inbounds i8, ptr %tmp, i64 %sign_len
  store i8 %fch, ptr %fdst, align 1
  %dot_idx = add i64 %sign_len, 1
  %dot_p = getelementptr inbounds i8, ptr %tmp, i64 %dot_idx
  store i8 46, ptr %dot_p, align 1
  store i64 0, ptr %i, align 8
  br label %sci_loop
sci_loop:
  %kv = load i64, ptr %i, align 8
  %rem_digits = sub i64 %digits, 1
  %kmore = icmp slt i64 %kv, %rem_digits
  br i1 %kmore, label %sci_body, label %sci_tail
sci_body:
  %src_idx0 = add i64 %sign_len, %kv
  %src_idx = add i64 %src_idx0, 1
  %sp = getelementptr inbounds i8, ptr %buf, i64 %src_idx
  %sd = load i8, ptr %sp, align 1
  %dst_idx0 = add i64 %sign_len, %kv
  %dst_idx = add i64 %dst_idx0, 2
  %dp = getelementptr inbounds i8, ptr %tmp, i64 %dst_idx
  store i8 %sd, ptr %dp, align 1
  %kv1 = add nuw nsw i64 %kv, 1 ; archx.proof kind=range value=%kv1 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  store i64 %kv1, ptr %i, align 8
  br label %sci_loop
sci_tail:
  %exp = sub i64 %digits, 1
  %tens = udiv i64 %exp, 10
  %ones = urem i64 %exp, 10
  %tens8 = add i64 %tens, 48
  %tens_t = trunc i64 %tens8 to i8
  %ones8 = add i64 %ones, 48
  %ones_t = trunc i64 %ones8 to i8
  %ebase0 = add i64 %sign_len, %digits
  %ebase = add i64 %ebase0, 1
  %ep = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  store i8 101, ptr %ep, align 1
  %pp = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  %pp2 = getelementptr inbounds i8, ptr %pp, i64 1
  store i8 43, ptr %pp2, align 1
  %tp = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  %tp2 = getelementptr inbounds i8, ptr %tp, i64 2
  store i8 %tens_t, ptr %tp2, align 1
  %op = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  %op2 = getelementptr inbounds i8, ptr %op, i64 3
  store i8 %ones_t, ptr %op2, align 1
  %np = getelementptr inbounds i8, ptr %tmp, i64 %ebase
  %np2 = getelementptr inbounds i8, ptr %np, i64 4
  store i8 0, ptr %np2, align 1
  %out_len0 = add i64 %sign_len, %digits
  %out_len = add i64 %out_len0, 5
  %copy_len = add i64 %out_len, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %buf, ptr nonnull align 1 %tmp, i64 %copy_len, i1 false)
  ret i64 %out_len
sci_parse:
  ; Scientific notation from %g. Python keeps scientific for exponent < -4 or >= 16; for the
  ; -4..15 gap (e.g. `%.1g` of 1e15 -> `1e+15`) convert back to fixed digits.
  %ei = load i64, ptr %eidx, align 8
  %ei1 = add i64 %ei, 1
  store i64 %ei1, ptr %i, align 8
  store i64 0, ptr %expv, align 8
  ; exponent sign is at buf[ei1]
  %pchp = getelementptr inbounds i8, ptr %buf, i64 %ei1
  %epch = load i8, ptr %pchp, align 1
  %expnegch = icmp eq i8 %epch, 45
  %expposch = icmp eq i8 %epch, 43
  %anysign = or i1 %expnegch, %expposch
  br i1 %anysign, label %expsign, label %exploop
expsign:
  %ei2 = add i64 %ei1, 1
  store i64 %ei2, ptr %i, align 8
  br label %exploop
exploop:
  %jv = load i64, ptr %i, align 8
  %jmore = icmp slt i64 %jv, %n
  br i1 %jmore, label %expbody, label %expdone
expbody:
  %jchp = getelementptr inbounds i8, ptr %buf, i64 %jv
  %jch = load i8, ptr %jchp, align 1
  %ge48 = icmp uge i8 %jch, 48
  %le57 = icmp ule i8 %jch, 57
  %isdig = and i1 %ge48, %le57
  br i1 %isdig, label %expdig, label %expdone
expdig:
  %dv64 = zext i8 %jch to i64
  %dval = sub i64 %dv64, 48
  %ev = load i64, ptr %expv, align 8
  %ev10 = mul i64 %ev, 10
  %evn = add i64 %ev10, %dval
  store i64 %evn, ptr %expv, align 8
  %jv1 = add i64 %jv, 1
  store i64 %jv1, ptr %i, align 8
  br label %exploop
expdone:
  %evf = load i64, ptr %expv, align 8
  %evnegnum = sub i64 0, %evf
  ; %expnegch dominates this block from sci_parse's entry block
  %evres = select i1 %expnegch, i64 %evnegnum, i64 %evf
  %lt_min = icmp slt i64 %evres, -4
  br i1 %lt_min, label %ret_orig, label %chk_emax
chk_emax:
  %gt_max = icmp sgt i64 %evres, 15
  br i1 %gt_max, label %ret_orig, label %sci_to_fixed
sci_to_fixed:
  %sneg = icmp slt i64 %bits, 0
  %slen = select i1 %sneg, i64 1, i64 0
  store i64 %slen, ptr %i, align 8
  store i64 0, ptr %dcount, align 8
  br label %digloop
digloop:
  %di = load i64, ptr %i, align 8
  %dei = load i64, ptr %eidx, align 8
  %dloopmore = icmp slt i64 %di, %dei
  br i1 %dloopmore, label %digbody, label %digdone
digbody:
  %dchp = getelementptr inbounds i8, ptr %buf, i64 %di
  %ddch = load i8, ptr %dchp, align 1
  %dchdot = icmp eq i8 %ddch, 46
  br i1 %dchdot, label %digskip, label %digstore
digstore:
  %dc = load i64, ptr %dcount, align 8
  %dptr = getelementptr inbounds i8, ptr %digs, i64 %dc
  store i8 %ddch, ptr %dptr, align 1
  %dc1 = add i64 %dc, 1
  store i64 %dc1, ptr %dcount, align 8
  br label %digskip
digskip:
  %di1 = add i64 %di, 1
  store i64 %di1, ptr %i, align 8
  br label %digloop
digdone:
  store i64 0, ptr %outi, align 8
  br i1 %sneg, label %cf_sign, label %cf_after_sign
cf_sign:
  store i8 45, ptr %tmp, align 1
  store i64 1, ptr %outi, align 8
  br label %cf_after_sign
cf_after_sign:
  %expneg = icmp slt i64 %evres, 0
  br i1 %expneg, label %cf_neg, label %cf_pos
cf_pos:
  %intdigits = add i64 %evres, 1
  %dcval = load i64, ptr %dcount, align 8
  %dcle = icmp sle i64 %dcval, %intdigits
  br i1 %dcle, label %cf_pos_short, label %cf_pos_split
cf_pos_short:
  store i64 0, ptr %j, align 8
  br label %cf_copy_all_loop
cf_copy_all_loop:
  %cj = load i64, ptr %j, align 8
  %cmore = icmp slt i64 %cj, %dcval
  br i1 %cmore, label %cf_copy_all_body, label %cf_append_zeros
cf_copy_all_body:
  %cdp = getelementptr inbounds i8, ptr %digs, i64 %cj
  %cch = load i8, ptr %cdp, align 1
  %coi = load i64, ptr %outi, align 8
  %cop = getelementptr inbounds i8, ptr %tmp, i64 %coi
  store i8 %cch, ptr %cop, align 1
  %coi1 = add i64 %coi, 1
  store i64 %coi1, ptr %outi, align 8
  %cj1 = add i64 %cj, 1
  store i64 %cj1, ptr %j, align 8
  br label %cf_copy_all_loop
cf_append_zeros:
  %zeros = sub i64 %intdigits, %dcval
  store i64 0, ptr %j, align 8
  br label %cf_zloop
cf_zloop:
  %zj = load i64, ptr %j, align 8
  %zmore = icmp slt i64 %zj, %zeros
  br i1 %zmore, label %cf_zbody, label %cf_dot0
cf_zbody:
  %zoi = load i64, ptr %outi, align 8
  %zop = getelementptr inbounds i8, ptr %tmp, i64 %zoi
  store i8 48, ptr %zop, align 1
  %zoi1 = add i64 %zoi, 1
  store i64 %zoi1, ptr %outi, align 8
  %zj1 = add i64 %zj, 1
  store i64 %zj1, ptr %j, align 8
  br label %cf_zloop
cf_dot0:
  %doi = load i64, ptr %outi, align 8
  %dop = getelementptr inbounds i8, ptr %tmp, i64 %doi
  store i8 46, ptr %dop, align 1
  %doi1 = add i64 %doi, 1
  %dop2 = getelementptr inbounds i8, ptr %tmp, i64 %doi1
  store i8 48, ptr %dop2, align 1
  %doi2 = add i64 %doi, 2
  store i64 %doi2, ptr %outi, align 8
  br label %cf_finish
cf_pos_split:
  store i64 0, ptr %j, align 8
  br label %cf_split_loop
cf_split_loop:
  %sj = load i64, ptr %j, align 8
  %smore = icmp slt i64 %sj, %dcval
  br i1 %smore, label %cf_split_body, label %cf_finish
cf_split_body:
  %is_split = icmp eq i64 %sj, %intdigits
  br i1 %is_split, label %cf_split_dot, label %cf_split_copy
cf_split_dot:
  %soi = load i64, ptr %outi, align 8
  %sop = getelementptr inbounds i8, ptr %tmp, i64 %soi
  store i8 46, ptr %sop, align 1
  %soi1 = add i64 %soi, 1
  store i64 %soi1, ptr %outi, align 8
  br label %cf_split_copy
cf_split_copy:
  %scp = getelementptr inbounds i8, ptr %digs, i64 %sj
  %sch = load i8, ptr %scp, align 1
  %soi2 = load i64, ptr %outi, align 8
  %sop2 = getelementptr inbounds i8, ptr %tmp, i64 %soi2
  store i8 %sch, ptr %sop2, align 1
  %soi3 = add i64 %soi2, 1
  store i64 %soi3, ptr %outi, align 8
  %sj1 = add i64 %sj, 1
  store i64 %sj1, ptr %j, align 8
  br label %cf_split_loop
cf_neg:
  %dcneg = load i64, ptr %dcount, align 8
  %noi = load i64, ptr %outi, align 8
  %nop = getelementptr inbounds i8, ptr %tmp, i64 %noi
  store i8 48, ptr %nop, align 1
  %noi1 = add i64 %noi, 1
  %nopp = getelementptr inbounds i8, ptr %tmp, i64 %noi1
  store i8 46, ptr %nopp, align 1
  %noi2 = add i64 %noi, 2
  store i64 %noi2, ptr %outi, align 8
  %nneg = sub i64 0, %evres
  %nzeros = sub i64 %nneg, 1
  store i64 0, ptr %j, align 8
  br label %cf_nzloop
cf_nzloop:
  %nzj = load i64, ptr %j, align 8
  %nzmore = icmp slt i64 %nzj, %nzeros
  br i1 %nzmore, label %cf_nzbody, label %cf_ncopy_init
cf_nzbody:
  %nzoi = load i64, ptr %outi, align 8
  %nzop = getelementptr inbounds i8, ptr %tmp, i64 %nzoi
  store i8 48, ptr %nzop, align 1
  %nzoi1 = add i64 %nzoi, 1
  store i64 %nzoi1, ptr %outi, align 8
  %nzj1 = add i64 %nzj, 1
  store i64 %nzj1, ptr %j, align 8
  br label %cf_nzloop
cf_ncopy_init:
  store i64 0, ptr %j, align 8
  br label %cf_ncopy_loop
cf_ncopy_loop:
  %ncj = load i64, ptr %j, align 8
  %ncmore = icmp slt i64 %ncj, %dcneg
  br i1 %ncmore, label %cf_ncopy_body, label %cf_finish
cf_ncopy_body:
  %ncp = getelementptr inbounds i8, ptr %digs, i64 %ncj
  %nch = load i8, ptr %ncp, align 1
  %ncoi = load i64, ptr %outi, align 8
  %ncop = getelementptr inbounds i8, ptr %tmp, i64 %ncoi
  store i8 %nch, ptr %ncop, align 1
  %ncoi1 = add i64 %ncoi, 1
  store i64 %ncoi1, ptr %outi, align 8
  %ncj1 = add i64 %ncj, 1
  store i64 %ncj1, ptr %j, align 8
  br label %cf_ncopy_loop
cf_finish:
  %foi = load i64, ptr %outi, align 8
  %fnul = getelementptr inbounds i8, ptr %tmp, i64 %foi
  store i8 0, ptr %fnul, align 1
  %fcopy = add i64 %foi, 1
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %buf, ptr nonnull align 1 %tmp, i64 %fcopy, i1 false)
  ret i64 %foi
append_dot0:
  %ap0 = getelementptr inbounds i8, ptr %buf, i64 %n
  store i8 46, ptr %ap0, align 1
  %adn1 = add nuw nsw i64 %n, 1 ; archx.proof kind=range value=%adn1 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  %ap1 = getelementptr inbounds i8, ptr %buf, i64 %adn1
  store i8 48, ptr %ap1, align 1
  %adn2 = add nuw nsw i64 %n, 2 ; archx.proof kind=range value=%adn2 site=runtime detail=float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64
  %ap2 = getelementptr inbounds i8, ptr %buf, i64 %adn2
  store i8 0, ptr %ap2, align 1
  ret i64 %adn2
ret_orig:
  ret i64 %n
}


define private fastcc %ArchxStr @archx_str_from_float(double %x, ptr %reg) {
entry:
  %buf = alloca [64 x i8], align 8
  %len = call fastcc i64 @archx_fmt_float_buf(double %x, ptr %buf)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %len, ptr %reg)
  ret %ArchxStr %s
}

@.fmt.i64s = private unnamed_addr constant [5 x i8] c"%lld\00", align 1

define private fastcc %ArchxStr @archx_str_from_int(i64 %n, ptr %reg) {
entry:
  %buf = alloca [32 x i8], align 8
  %n32 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.i64s, i64 %n)
  %len = sext i32 %n32 to i64
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %len, ptr %reg)
  ret %ArchxStr %s
}


define private fastcc i64 @archx_str_strip_chars_cplen(ptr %p) nounwind {
entry:
  %b = load i8, ptr %p, align 1
  %bu = zext i8 %b to i64
  %is1 = icmp ult i64 %bu, 128
  br i1 %is1, label %r1, label %c2
c2:
  %is2 = icmp ult i64 %bu, 224
  br i1 %is2, label %r2, label %c3
c3:
  %is3 = icmp ult i64 %bu, 240
  br i1 %is3, label %r3, label %r4
r1:
  ret i64 1
r2:
  ret i64 2
r3:
  ret i64 3
r4:
  ret i64 4
}

define private fastcc i1 @archx_str_strip_chars_has(ptr %sp, i64 %si, i64 %slen, ptr %cp, i64 %clen) nounwind {
entry:
  %sp_i = getelementptr inbounds i8, ptr %sp, i64 %si
  %empty_chars = icmp eq i64 %clen, 0
  br i1 %empty_chars, label %ws, label %cps
ws:
  %wc = load i8, ptr %sp_i, align 1
  %ws1 = icmp eq i8 %wc, 32
  %wcs = sub i8 %wc, 9
  %ws2 = icmp ult i8 %wcs, 5
  %wres = or i1 %ws1, %ws2
  ret i1 %wres
cps:
  %snb = call fastcc i64 @archx_str_strip_chars_cplen(ptr %sp_i)
  %avail = sub i64 %slen, %si
  br label %cloop
cloop:
  %j = phi i64 [ 0, %cps ], [ %j_next, %cnext ]
  %more = icmp ult i64 %j, %clen
  br i1 %more, label %ccheck, label %no
ccheck:
  %cp_j = getelementptr inbounds i8, ptr %cp, i64 %j
  %cnb = call fastcc i64 @archx_str_strip_chars_cplen(ptr %cp_j)
  %fits = icmp ule i64 %cnb, %avail
  br i1 %fits, label %lfits, label %cnext
lfits:
  %same = icmp eq i64 %snb, %cnb
  br i1 %same, label %bcmp, label %cnext
bcmp:
  br label %bloop
bloop:
  %k = phi i64 [ 0, %bcmp ], [ %k_next, %bnext ]
  %done = icmp uge i64 %k, %snb
  br i1 %done, label %yes, label %bcheck
bcheck:
  %ap = getelementptr inbounds i8, ptr %sp_i, i64 %k
  %bp = getelementptr inbounds i8, ptr %cp_j, i64 %k
  %av = load i8, ptr %ap, align 1
  %bv = load i8, ptr %bp, align 1
  %eq = icmp eq i8 %av, %bv
  br i1 %eq, label %bnext, label %cnext
bnext:
  %k_next = add i64 %k, 1
  br label %bloop
cnext:
  %j_next = add i64 %j, %cnb
  br label %cloop
yes:
  ret i1 true
no:
  ret i1 false
}

define private fastcc %ArchxStr @archx_str_strip_chars(%ArchxStr %s, %ArchxStr %chars, i64 %mode, ptr %reg) {
entry:
  %stmp = alloca [16 x i8], align 8
  %ctmp = alloca [16 x i8], align 8
  %sw0 = extractvalue %ArchxStr %s, 0
  %sw1 = extractvalue %ArchxStr %s, 1
  %slen = and i64 %sw0, 4294967295
  %sshort = icmp ule i64 %slen, 12
  br i1 %sshort, label %smat, label %slong
smat:
  store i64 %sw0, ptr %stmp, align 8
  %st8 = getelementptr inbounds i8, ptr %stmp, i64 8
  store i64 %sw1, ptr %st8, align 8
  %sb0 = getelementptr inbounds i8, ptr %stmp, i64 4
  br label %smerged
slong:
  %sraw = and i64 %sw1, -4
  %sb1 = inttoptr i64 %sraw to ptr
  br label %smerged
smerged:
  %sp = phi ptr [ %sb0, %smat ], [ %sb1, %slong ]
  %cw0 = extractvalue %ArchxStr %chars, 0
  %cw1 = extractvalue %ArchxStr %chars, 1
  %clen = and i64 %cw0, 4294967295
  %cshort = icmp ule i64 %clen, 12
  br i1 %cshort, label %cmat, label %clong
cmat:
  store i64 %cw0, ptr %ctmp, align 8
  %ct8 = getelementptr inbounds i8, ptr %ctmp, i64 8
  store i64 %cw1, ptr %ct8, align 8
  %cb0 = getelementptr inbounds i8, ptr %ctmp, i64 4
  br label %cmerged
clong:
  %craw = and i64 %cw1, -4
  %cb1 = inttoptr i64 %craw to ptr
  br label %cmerged
cmerged:
  %cp = phi ptr [ %cb0, %cmat ], [ %cb1, %clong ]
  br label %trim_l
trim_l:
  %lo = phi i64 [ 0, %cmerged ], [ %lo_next, %trim_l_ws ]
  %lmore = icmp ult i64 %lo, %slen
  br i1 %lmore, label %lcheck_mode, label %ret_empty
lcheck_mode:
  %do_l = icmp ne i64 %mode, 2
  br i1 %do_l, label %lchk, label %lskip
lchk:
  %lhas = call fastcc i1 @archx_str_strip_chars_has(ptr %sp, i64 %lo, i64 %slen, ptr %cp, i64 %clen)
  br i1 %lhas, label %trim_l_ws, label %lskip
lskip:
  br label %trim_r
trim_l_ws:
  %lptr = getelementptr inbounds i8, ptr %sp, i64 %lo
  %lnb = call fastcc i64 @archx_str_strip_chars_cplen(ptr %lptr)
  %lo_next = add i64 %lo, %lnb
  br label %trim_l
trim_r:
  %hi = phi i64 [ %slen, %lskip ], [ %rstart, %trim_r_ws ]
  %rgt = icmp ugt i64 %hi, %lo
  br i1 %rgt, label %rcheck_mode, label %ret_empty
rcheck_mode:
  %do_r = icmp ne i64 %mode, 1
  br i1 %do_r, label %rfind, label %rskip
rfind:
  %hprev = sub i64 %hi, 1
  %rptr = getelementptr inbounds i8, ptr %sp, i64 %hprev
  %rb = load i8, ptr %rptr, align 1
  %rmask = and i8 %rb, -64
  %rcont = icmp eq i8 %rmask, -128
  %rnb = call fastcc i64 @archx_str_strip_chars_cplen(ptr %rptr)
  %rstart = sub i64 %hi, %rnb
  br i1 %rcont, label %trim_r_ws, label %rchk
rchk:
  %rhas = call fastcc i1 @archx_str_strip_chars_has(ptr %sp, i64 %rstart, i64 %slen, ptr %cp, i64 %clen)
  br i1 %rhas, label %trim_r_ws, label %rskip
trim_r_ws:
  br label %trim_r
rskip:
  br label %build
build:
  %sp2 = getelementptr inbounds i8, ptr %sp, i64 %lo
  %nlen = sub i64 %hi, %lo
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %sp2, i64 %nlen, ptr %reg)
  ret %ArchxStr %res
ret_empty:
  ret %ArchxStr zeroinitializer
}


define private fastcc %ArchxStr @archx_str_case(%ArchxStr %s, i1 %upper, ptr %reg) {
entry:
  %tmp = alloca [12 x i8], align 4
  %sbuf = alloca [64 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %z = icmp eq i64 %len, 0
  br i1 %z, label %ret_empty, label %mat
ret_empty:
  ret %ArchxStr zeroinitializer
mat:
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %alloc_dst
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %alloc_dst
alloc_dst:
  %src = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  %fits = icmp ule i64 %len, 64
  br i1 %fits, label %use_stack, label %use_heap
use_stack:
  br label %loop_pre
use_heap:
  %hp = call noalias ptr @malloc(i64 %len)
  %hn = icmp eq ptr %hp, null
  br i1 %hn, label %oom, label %loop_pre
oom:
  call void @archx_oom_fail()
  unreachable
loop_pre:
  %dst = phi ptr [ %sbuf, %use_stack ], [ %hp, %use_heap ]
  %on_heap = phi i1 [ false, %use_stack ], [ true, %use_heap ]
  br label %loop
loop:
  %i = phi i64 [ 0, %loop_pre ], [ %inext, %loop ]
  %sp = getelementptr inbounds i8, ptr %src, i64 %i
  %c = load i8, ptr %sp, align 1
  %lo_s = sub i8 %c, 97
  %is_lo = icmp ult i8 %lo_s, 26
  %hi_s = sub i8 %c, 65
  %is_hi = icmp ult i8 %hi_s, 26
  %to_up = and i1 %upper, %is_lo
  %not_up = xor i1 %upper, true
  %to_lo = and i1 %not_up, %is_hi
  %up_c = sub i8 %c, 32
  %lo_c = add i8 %c, 32
  %c1 = select i1 %to_up, i8 %up_c, i8 %c
  %c2 = select i1 %to_lo, i8 %lo_c, i8 %c1
  %dp = getelementptr inbounds i8, ptr %dst, i64 %i
  store i8 %c2, ptr %dp, align 1
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=runtime detail=case-conversion loop index i < string length <= 2^32-1; i + 1 fits i64
  %more = icmp ult i64 %inext, %len
  br i1 %more, label %loop, label %finish
finish:
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %dst, i64 %len, ptr %reg)
  br i1 %on_heap, label %do_free, label %done
do_free:
  call void @free(ptr %dst)
  br label %done
done:
  ret %ArchxStr %res
}


define private fastcc %ArchxVec @archx_str_split_ws(%ArchxStr %s) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %slen = and i64 %w0, 4294967295
  %short = icmp ule i64 %slen, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p32 = trunc i64 %p4 to i32
  store i32 %p32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %scan_pre
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %scan_pre
scan_pre:
  %data = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  br label %skip_ws
skip_ws:
  %i = phi i64 [ 0, %scan_pre ], [ %i_ws, %ws_adv ], [ %j, %pushed ]
  %vptr = phi ptr [ null, %scan_pre ], [ %vptr, %ws_adv ], [ %vptr_next, %pushed ]
  %vlen = phi i64 [ 0, %scan_pre ], [ %vlen, %ws_adv ], [ %vlen_next, %pushed ]
  %vcap = phi i64 [ 0, %scan_pre ], [ %vcap, %ws_adv ], [ %vcap_next, %pushed ]
  %more = icmp ult i64 %i, %slen
  br i1 %more, label %chk_ws, label %done
chk_ws:
  %cp = getelementptr inbounds i8, ptr %data, i64 %i
  %c = load i8, ptr %cp, align 1
  %s1 = icmp eq i8 %c, 32
  %cs = sub i8 %c, 9
  %s2 = icmp ult i8 %cs, 5
  %is_ws = or i1 %s1, %s2
  br i1 %is_ws, label %ws_adv, label %tok_loop_pre
ws_adv:
  %i_ws = add nuw nsw i64 %i, 1 ; archx.proof kind=range value=%i_ws site=runtime detail=split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64
  br label %skip_ws
tok_loop_pre:
  br label %tok_loop
tok_loop:
  %j = phi i64 [ %i, %tok_loop_pre ], [ %jnext, %tok_adv ]
  %jmore = icmp ult i64 %j, %slen
  br i1 %jmore, label %tok_chk, label %emit_tok
tok_chk:
  %jp = getelementptr inbounds i8, ptr %data, i64 %j
  %jc = load i8, ptr %jp, align 1
  %js1 = icmp eq i8 %jc, 32
  %jcs = sub i8 %jc, 9
  %js2 = icmp ult i8 %jcs, 5
  %jws = or i1 %js1, %js2
  br i1 %jws, label %emit_tok, label %tok_adv
tok_adv:
  %jnext = add nuw nsw i64 %j, 1 ; archx.proof kind=range value=%jnext site=runtime detail=split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64
  br label %tok_loop
emit_tok:
  %tptr = getelementptr inbounds i8, ptr %data, i64 %i
  %tlen = sub nuw nsw i64 %j, %i ; archx.proof kind=range value=%tlen site=runtime detail=split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64
  %elem = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %tptr, i64 %tlen, ptr null)
  %full = icmp sge i64 %vlen, %vcap
  br i1 %full, label %grow, label %store_elem
grow:
  %zc = icmp eq i64 %vcap, 0
  %dc = shl i64 %vcap, 1
  %ncap = select i1 %zc, i64 4, i64 %dc
  %bytes = shl i64 %ncap, 4
  %was_null = icmp eq ptr %vptr, null
  br i1 %was_null, label %gmalloc, label %grealloc
gmalloc:
  %mp = call noalias align 16 ptr @malloc(i64 %bytes)
  %mn = icmp eq ptr %mp, null
  br i1 %mn, label %oom, label %store_elem
grealloc:
  %rp = call align 16 ptr @realloc(ptr %vptr, i64 %bytes)
  %rn = icmp eq ptr %rp, null
  br i1 %rn, label %oom, label %store_elem
oom:
  call void @archx_oom_fail()
  unreachable
store_elem:
  %vptr_next = phi ptr [ %vptr, %emit_tok ], [ %mp, %gmalloc ], [ %rp, %grealloc ]
  %vcap_next = phi i64 [ %vcap, %emit_tok ], [ %ncap, %gmalloc ], [ %ncap, %grealloc ]
  %ep = getelementptr inbounds %ArchxStr, ptr %vptr_next, i64 %vlen
  store %ArchxStr %elem, ptr %ep, align 8
  %vlen_next = add nuw nsw i64 %vlen, 1 ; archx.proof kind=range value=%vlen_next site=runtime detail=split bounds keep 0 <= i <= j <= string length <= 2^32-1 and result count <= slen+1; increments fit i64
  br label %pushed
pushed:
  br label %skip_ws
done:
  %v0 = insertvalue %ArchxVec poison, i64 %vlen, 0
  %v1 = insertvalue %ArchxVec %v0, i64 %vcap, 1
  %v2 = insertvalue %ArchxVec %v1, ptr %vptr, 2
  ret %ArchxVec %v2
}

declare i32 @sprintf(ptr nocapture writeonly, ptr nocapture readonly, ...) nounwind
declare i32 @snprintf(ptr, i64, ptr, ...) nounwind
declare double @strtod(ptr nocapture readonly, ptr nocapture writeonly) nounwind
@__archx_any_loc = thread_local global i64 0, align 8


!llvm.module.flags = !{!0, !1, !2, !3}
!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}

!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40}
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
