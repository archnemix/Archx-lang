; Archx LLVM IR module
source_filename = "arrays.archx.lang"
; archx.dialect=native version=1 source=directive

%ArchxVec = type { i64, i64, ptr }
%ArchxStr = type { i64, i64 }
%ArchxRegion = type { ptr, ptr, ptr, ptr }

@.fmt.str = private unnamed_addr constant [4 x i8] c"%s\0A\00", align 1
@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.true = private unnamed_addr constant [5 x i8] c"true\00", align 1
@.str.false = private unnamed_addr constant [6 x i8] c"false\00", align 1
@.fmt.int.elem = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@.fmt.lbrack = private unnamed_addr constant [2 x i8] c"[\00", align 1
@.fmt.sep = private unnamed_addr constant [3 x i8] c", \00", align 1
@.fmt.rbrack = private unnamed_addr constant [3 x i8] c"]\0A\00", align 1

define internal fastcc i64 @archx_fn_6_arrays_3_dot(%ArchxVec %arg.a, %ArchxVec %arg.b) {
entry:
  %var.total.0 = alloca i64, align 8
  %for.i.2 = alloca i64, align 8
  %for.last.i.3 = alloca i64, align 8
  store i64 0, ptr %var.total.0, align 8
  %t1 = extractvalue %ArchxVec %arg.a, 0
  store i64 0, ptr %for.i.2, align 8
  store i64 0, ptr %for.last.i.3, align 8
  %t4 = extractvalue %ArchxVec %arg.b, 0
  %t5 = icmp ule i64 %t1, %t4
  br i1 %t5, label %for.fast.cond.0, label %for.cond.3
for.fast.cond.0:
  %t6 = load i64, ptr %for.i.2, align 8
  %t7 = icmp slt i64 %t6, %t1
  br i1 %t7, label %for.fast.body.1, label %for.end.6
for.fast.body.1:
  store i64 %t6, ptr %for.last.i.3, align 8
  %t8 = load i64, ptr %var.total.0, align 8
  %t9 = load i64, ptr %for.last.i.3, align 8
  ; archx.proof kind=loop-bound value=bounds:a[i] site=bounds-elided line=7 detail=for-loop induction variable `i` is bounded by `len(a)`; the array length does not change in the loop body
  %t10 = extractvalue %ArchxVec %arg.a, 2
  %t11 = getelementptr inbounds i64, ptr %t10, i64 %t9
  %t12 = load i64, ptr %t11, align 8
  %t13 = load i64, ptr %for.last.i.3, align 8
  ; archx.proof kind=loop-bound value=bounds:b[i] site=bounds-elided line=7 detail=for-loop induction variable `i` is bounded by `len(b)`; the array length does not change in the loop body
  %t14 = extractvalue %ArchxVec %arg.b, 2
  %t15 = getelementptr inbounds i64, ptr %t14, i64 %t13
  %t16 = load i64, ptr %t15, align 8
  %t17 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t12, i64 %t16)
  %t18 = extractvalue { i64, i1 } %t17, 0
  %t19 = extractvalue { i64, i1 } %t17, 1
  br i1 %t19, label %overflow.mul.7, label %overflow.ok.8
overflow.mul.7:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.8:
  %t20 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t8, i64 %t18)
  %t21 = extractvalue { i64, i1 } %t20, 0
  %t22 = extractvalue { i64, i1 } %t20, 1
  br i1 %t22, label %overflow.add.9, label %overflow.ok.10
overflow.add.9:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.10:
  store i64 %t21, ptr %var.total.0, align 8
  br label %for.fast.step.2
for.fast.step.2:
  %t23 = load i64, ptr %for.i.2, align 8
  %t24 = add nsw i64 %t23, 1 ; archx.proof kind=loop-bound value=%t24 site=loop-step line=6 detail=for-loop step: induction variable `i` is guarded by `i < end` with step 1, so i + 1 <= end <= i64::MAX; step counter increments are non-negative
  store i64 %t24, ptr %for.i.2, align 8
  br label %for.fast.cond.0
for.cond.3:
  %t25 = load i64, ptr %for.i.2, align 8
  %t26 = icmp slt i64 %t25, %t1
  br i1 %t26, label %for.body.4, label %for.end.6
for.body.4:
  store i64 %t25, ptr %for.last.i.3, align 8
  %t27 = load i64, ptr %var.total.0, align 8
  %t28 = load i64, ptr %for.last.i.3, align 8
  ; archx.proof kind=loop-bound value=bounds:a[i] site=bounds-elided line=7 detail=for-loop induction variable `i` is bounded by `len(a)`; the array length does not change in the loop body
  %t29 = extractvalue %ArchxVec %arg.a, 2
  %t30 = getelementptr inbounds i64, ptr %t29, i64 %t28
  %t31 = load i64, ptr %t30, align 8
  %t32 = load i64, ptr %for.last.i.3, align 8
  %t33 = extractvalue %ArchxVec %arg.b, 0
  %t34 = icmp slt i64 %t32, 0
  %t35 = add i64 %t32, %t33
  %t36 = select i1 %t34, i64 %t35, i64 %t32
  %t37 = icmp uge i64 %t36, %t33
  br i1 %t37, label %nidx.oob.11, label %nidx.ok.12
nidx.oob.11:
  call void @archx_bounds_fail(i64 %t32, i64 %t33)
  unreachable
nidx.ok.12:
  %t38 = extractvalue %ArchxVec %arg.b, 2
  %t39 = getelementptr inbounds i64, ptr %t38, i64 %t36
  %t40 = load i64, ptr %t39, align 8
  %t41 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t31, i64 %t40)
  %t42 = extractvalue { i64, i1 } %t41, 0
  %t43 = extractvalue { i64, i1 } %t41, 1
  br i1 %t43, label %overflow.mul.13, label %overflow.ok.14
overflow.mul.13:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.14:
  %t44 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t27, i64 %t42)
  %t45 = extractvalue { i64, i1 } %t44, 0
  %t46 = extractvalue { i64, i1 } %t44, 1
  br i1 %t46, label %overflow.add.15, label %overflow.ok.16
overflow.add.15:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.16:
  store i64 %t45, ptr %var.total.0, align 8
  br label %for.step.5
for.step.5:
  %t47 = load i64, ptr %for.i.2, align 8
  %t48 = add nsw i64 %t47, 1 ; archx.proof kind=loop-bound value=%t48 site=loop-step line=6 detail=for-loop slow-path step: induction variable `i` is guarded by `i < end` with step 1; i + 1 fits i64
  store i64 %t48, ptr %for.i.2, align 8
  br label %for.cond.3
for.end.6:
  %t49 = load i64, ptr %var.total.0, align 8
  ret i64 %t49
}

define internal fastcc i64 @archx_fn_6_arrays_11_sieve_count(i64 %arg.limit) {
entry:
  %frame.region.3 = alloca %ArchxRegion, align 8
  store %ArchxRegion zeroinitializer, ptr %frame.region.3, align 8
  %var.p.20 = alloca i64, align 8
  %var.j.42 = alloca i64, align 8
  %var.count.82 = alloca i64, align 8
  %for.i.83 = alloca i64, align 8
  %for.last.i.84 = alloca i64, align 8
  %t0 = icmp ugt i64 %arg.limit, 140737488355328
  br i1 %t0, label %repeat.bad.1, label %repeat.ok.0
repeat.bad.1:
  call void @archx_neg_len_fail(i64 %arg.limit)
  unreachable
repeat.ok.0:
  %t1 = icmp eq i64 %arg.limit, 0
  %t2 = select i1 %t1, i64 1, i64 %arg.limit
  %t4 = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %frame.region.3, i64 %t2)
  ; archx.proof kind=disjoint value=%t4 site=region-promote line=11 detail=escape analysis proved non-escaping list[bool] repeat with dynamic count does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free
  %t5 = sub nsw i64 0, %arg.limit ; archx.proof kind=range value=%t5 site=arithmetic line=11 detail=emit_repeat_count_check guarantees 0 <= count <= MAX_ARRAY_LEN (2^47), so -count fits i64
  %t6 = zext i1 true to i8
  call void @llvm.memset.p0.i64(ptr nonnull align 16 %t4, i8 %t6, i64 %arg.limit, i1 false)
  %t7 = insertvalue %ArchxVec poison, i64 %arg.limit, 0
  %t8 = insertvalue %ArchxVec %t7, i64 %t5, 1
  %t9 = insertvalue %ArchxVec %t8, ptr %t4, 2
  ; archx.proof kind=disjoint value=%t9 site=region-promote line=11 detail=escape analysis proved binding `is_prime` of type `list[bool]` never escapes its frame; its initializer performed 1 implicit frame-region allocation(s) instead of heap malloc/free
  %t10 = extractvalue %ArchxVec %t9, 0
  %t11 = icmp uge i64 0, %t10
  br i1 %t11, label %idx.oob.3, label %idx.ok.2
idx.oob.3:
  call void @archx_bounds_fail(i64 0, i64 %t10)
  unreachable
idx.ok.2:
  %t12 = extractvalue %ArchxVec %t9, 2
  %t13 = getelementptr inbounds i8, ptr %t12, i64 0
  %t14 = zext i1 false to i8
  store i8 %t14, ptr %t13, align 1
  %t15 = extractvalue %ArchxVec %t9, 0
  %t16 = icmp uge i64 1, %t15
  br i1 %t16, label %idx.oob.5, label %idx.ok.4
idx.oob.5:
  call void @archx_bounds_fail(i64 1, i64 %t15)
  unreachable
idx.ok.4:
  %t17 = extractvalue %ArchxVec %t9, 2
  %t18 = getelementptr inbounds i8, ptr %t17, i64 1
  %t19 = zext i1 false to i8
  store i8 %t19, ptr %t18, align 1
  store i64 2, ptr %var.p.20, align 8
  br label %while.cond.6
while.cond.6:
  %t21 = load i64, ptr %var.p.20, align 8
  %t22 = load i64, ptr %var.p.20, align 8
  %t23 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t21, i64 %t22)
  %t24 = extractvalue { i64, i1 } %t23, 0
  %t25 = extractvalue { i64, i1 } %t23, 1
  br i1 %t25, label %overflow.mul.9, label %overflow.ok.10
overflow.mul.9:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.10:
  %t26 = icmp slt i64 %t24, %arg.limit
  br i1 %t26, label %while.body.7, label %while.end.8
while.body.7:
  %t27 = load i64, ptr %var.p.20, align 8
  %t28 = extractvalue %ArchxVec %t9, 0
  %t29 = icmp slt i64 %t27, 0
  %t30 = add i64 %t27, %t28
  %t31 = select i1 %t29, i64 %t30, i64 %t27
  %t32 = icmp uge i64 %t31, %t28
  br i1 %t32, label %nidx.oob.11, label %nidx.ok.12
nidx.oob.11:
  call void @archx_bounds_fail(i64 %t27, i64 %t28)
  unreachable
nidx.ok.12:
  %t33 = extractvalue %ArchxVec %t9, 2
  %t34 = getelementptr inbounds i8, ptr %t33, i64 %t31
  %t35 = load i8, ptr %t34, align 1
  %t36 = trunc i8 %t35 to i1
  br i1 %t36, label %if.then.13, label %if.else.14
if.then.13:
  %t37 = load i64, ptr %var.p.20, align 8
  %t38 = load i64, ptr %var.p.20, align 8
  %t39 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t37, i64 %t38)
  %t40 = extractvalue { i64, i1 } %t39, 0
  %t41 = extractvalue { i64, i1 } %t39, 1
  br i1 %t41, label %overflow.mul.16, label %overflow.ok.17
overflow.mul.16:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.17:
  store i64 %t40, ptr %var.j.42, align 8
  %t43 = load i64, ptr %var.j.42, align 8
  %t44 = icmp sge i64 %t43, 0
  %t45 = icmp ule i64 %arg.limit, 140737488355328
  %t46 = and i1 %t44, %t45
  %t47 = load i64, ptr %var.p.20, align 8
  %t48 = sub i64 %t47, 1
  %t49 = icmp ult i64 %t48, 140737488355328
  %t50 = and i1 %t46, %t49
  br i1 %t50, label %while.fast.cond.18, label %while.cond.20
while.fast.cond.18:
  %t51 = load i64, ptr %var.j.42, align 8
  %t52 = icmp slt i64 %t51, %arg.limit
  br i1 %t52, label %while.fast.body.19, label %while.end.22
while.fast.body.19:
  %t53 = load i64, ptr %var.j.42, align 8
  ; archx.proof kind=loop-bound value=bounds:is_prime[j] site=bounds-elided line=20 detail=for-loop induction variable `j` lies in [0, limit) and array `is_prime` has length `limit`
  %t54 = extractvalue %ArchxVec %t9, 2
  %t55 = getelementptr inbounds i8, ptr %t54, i64 %t53
  %t56 = zext i1 false to i8
  store i8 %t56, ptr %t55, align 1
  %t57 = load i64, ptr %var.j.42, align 8
  %t58 = load i64, ptr %var.p.20, align 8
  %t59 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t57, i64 %t58)
  %t60 = extractvalue { i64, i1 } %t59, 0
  %t61 = extractvalue { i64, i1 } %t59, 1
  br i1 %t61, label %overflow.add.23, label %overflow.ok.24
overflow.add.23:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.24:
  store i64 %t60, ptr %var.j.42, align 8
  br label %while.fast.cond.18
while.cond.20:
  %t62 = load i64, ptr %var.j.42, align 8
  %t63 = icmp slt i64 %t62, %arg.limit
  br i1 %t63, label %while.body.21, label %while.end.22
while.body.21:
  %t64 = load i64, ptr %var.j.42, align 8
  %t65 = extractvalue %ArchxVec %t9, 0
  %t66 = icmp slt i64 %t64, 0
  %t67 = add i64 %t64, %t65
  %t68 = select i1 %t66, i64 %t67, i64 %t64
  %t69 = icmp uge i64 %t68, %t65
  br i1 %t69, label %nasgn.oob.25, label %nasgn.ok.26
nasgn.oob.25:
  call void @archx_bounds_fail(i64 %t64, i64 %t65)
  unreachable
nasgn.ok.26:
  %t70 = extractvalue %ArchxVec %t9, 2
  %t71 = getelementptr inbounds i8, ptr %t70, i64 %t68
  %t72 = zext i1 false to i8
  store i8 %t72, ptr %t71, align 1
  %t73 = load i64, ptr %var.j.42, align 8
  %t74 = load i64, ptr %var.p.20, align 8
  %t75 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t73, i64 %t74)
  %t76 = extractvalue { i64, i1 } %t75, 0
  %t77 = extractvalue { i64, i1 } %t75, 1
  br i1 %t77, label %overflow.add.27, label %overflow.ok.28
overflow.add.27:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.28:
  store i64 %t76, ptr %var.j.42, align 8
  br label %while.cond.20
while.end.22:
  br label %if.merge.15
if.else.14:
  br label %if.merge.15
if.merge.15:
  %t78 = load i64, ptr %var.p.20, align 8
  %t79 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t78, i64 1)
  %t80 = extractvalue { i64, i1 } %t79, 0
  %t81 = extractvalue { i64, i1 } %t79, 1
  br i1 %t81, label %overflow.add.29, label %overflow.ok.30
overflow.add.29:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.30:
  store i64 %t80, ptr %var.p.20, align 8
  br label %while.cond.6
while.end.8:
  store i64 0, ptr %var.count.82, align 8
  store i64 2, ptr %for.i.83, align 8
  store i64 2, ptr %for.last.i.84, align 8
  br label %for.cond.31
for.cond.31:
  %t85 = load i64, ptr %for.i.83, align 8
  %t86 = icmp slt i64 %t85, %arg.limit
  br i1 %t86, label %for.body.32, label %for.end.34
for.body.32:
  store i64 %t85, ptr %for.last.i.84, align 8
  %t87 = load i64, ptr %for.last.i.84, align 8
  ; archx.proof kind=loop-bound value=bounds:is_prime[i] site=bounds-elided line=26 detail=for-loop induction variable `i` lies in [0, limit) and array `is_prime` has length `limit`
  %t88 = extractvalue %ArchxVec %t9, 2
  %t89 = getelementptr inbounds i8, ptr %t88, i64 %t87
  %t90 = load i8, ptr %t89, align 1
  %t91 = trunc i8 %t90 to i1
  br i1 %t91, label %if.then.35, label %if.else.36
if.then.35:
  %t92 = load i64, ptr %var.count.82, align 8
  %t93 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t92, i64 1)
  %t94 = extractvalue { i64, i1 } %t93, 0
  %t95 = extractvalue { i64, i1 } %t93, 1
  br i1 %t95, label %overflow.add.38, label %overflow.ok.39
overflow.add.38:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.39:
  store i64 %t94, ptr %var.count.82, align 8
  br label %if.merge.37
if.else.36:
  br label %if.merge.37
if.merge.37:
  br label %for.step.33
for.step.33:
  %t96 = load i64, ptr %for.i.83, align 8
  %t97 = add nsw i64 %t96, 1 ; archx.proof kind=loop-bound value=%t97 site=loop-step line=25 detail=for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64
  store i64 %t97, ptr %for.i.83, align 8
  br label %for.cond.31
for.end.34:
  %t98 = load i64, ptr %var.count.82, align 8
  %t99 = getelementptr inbounds %ArchxRegion, ptr %frame.region.3, i32 0, i32 2
  %t100 = load ptr, ptr %t99, align 8
  call fastcc void @archx_region_release_from(ptr %t100)
  ret i64 %t98
}

define internal fastcc %ArchxStr @archx_fn_6_arrays_8_classify(i64 %arg.score) {
entry:
  %t0 = icmp sge i64 %arg.score, 90
  br i1 %t0, label %if.then.0, label %if.else.1
if.then.0:
  ret %ArchxStr { i64 279172874241, i64 0 }
if.else.1:
  %t1 = icmp sge i64 %arg.score, 80
  br i1 %t1, label %if.then.3, label %if.else.4
if.then.3:
  ret %ArchxStr { i64 283467841537, i64 0 }
if.else.4:
  %t2 = icmp sge i64 %arg.score, 70
  br i1 %t2, label %if.then.6, label %if.else.7
if.then.6:
  ret %ArchxStr { i64 287762808833, i64 0 }
if.else.7:
  ret %ArchxStr { i64 300647710721, i64 0 }
if.merge.8:
  unreachable
if.merge.5:
  unreachable
if.merge.2:
  unreachable
}

define i32 @main(i32 %argc, ptr %argv) {
entry:
  %stack.vec.0 = alloca [32 x i8], align 16
  %print.idx.18 = alloca i64, align 8
  %var.stack.33 = alloca %ArchxVec, align 8
  %for.i.34 = alloca i64, align 8
  %for.last.i.35 = alloca i64, align 8
  %print.idx.95 = alloca i64, align 8
  %var.grade.134 = alloca %ArchxStr, align 8
  %t1 = getelementptr inbounds [32 x i8], ptr %stack.vec.0, i64 0, i64 0
  ; archx.proof kind=aligned value=%t1 site=stack-promote line=41 detail=non-escaping list[int] with constant count 4 (32 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage
  %t2 = getelementptr inbounds i64, ptr %t1, i64 0
  store i64 10, ptr %t2, align 8
  %t3 = getelementptr inbounds i64, ptr %t1, i64 1
  store i64 20, ptr %t3, align 8
  %t4 = getelementptr inbounds i64, ptr %t1, i64 2
  store i64 30, ptr %t4, align 8
  %t5 = getelementptr inbounds i64, ptr %t1, i64 3
  store i64 40, ptr %t5, align 8
  %t6 = insertvalue %ArchxVec poison, i64 4, 0
  %t7 = insertvalue %ArchxVec %t6, i64 -4, 1
  %t8 = insertvalue %ArchxVec %t7, ptr %t1, 2
  ; archx.proof kind=range value=bounds:nums[1] site=bounds-elided line=42 detail=constant index 1 lies in [0, 4) of known-length array `nums`
  %t9 = extractvalue %ArchxVec %t8, 2
  %t10 = getelementptr inbounds i64, ptr %t9, i64 1
  %t11 = load i64, ptr %t10, align 8
  %t12 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t11, i64 5)
  %t13 = extractvalue { i64, i1 } %t12, 0
  %t14 = extractvalue { i64, i1 } %t12, 1
  br i1 %t14, label %overflow.add.0, label %overflow.ok.1
overflow.add.0:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.1:
  store i64 %t13, ptr %t10, align 8
  %t15 = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)
  %t16 = extractvalue %ArchxVec %t8, 0
  %t17 = extractvalue %ArchxVec %t8, 2
  store i64 0, ptr %print.idx.18, align 8
  br label %print.cond.2
print.cond.2:
  %t19 = load i64, ptr %print.idx.18, align 8
  %t20 = icmp slt i64 %t19, %t16
  br i1 %t20, label %print.body.3, label %print.end.6
print.body.3:
  %t21 = icmp sgt i64 %t19, 0
  br i1 %t21, label %print.sep.4, label %print.elem.5
print.sep.4:
  %t22 = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %print.elem.5
print.elem.5:
  %t23 = getelementptr inbounds i64, ptr %t17, i64 %t19
  %t24 = load i64, ptr %t23, align 8
  %t25 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t24)
  %t26 = add nsw i64 %t19, 1 ; archx.proof kind=loop-bound value=%t26 site=loop-step line=43 detail=list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64
  store i64 %t26, ptr %print.idx.18, align 8
  br label %print.cond.2
print.end.6:
  %t27 = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack)
  %t28 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 4)
  %t29 = insertvalue %ArchxVec poison, i64 0, 0
  %t30 = insertvalue %ArchxVec %t29, i64 0, 1
  %t31 = insertvalue %ArchxVec %t30, ptr null, 2
  %t32 = call fastcc %ArchxVec @archx_vec_clone_i(%ArchxVec %t31)
  store %ArchxVec %t32, ptr %var.stack.33, align 8
  store i64 1, ptr %for.i.34, align 8
  store i64 1, ptr %for.last.i.35, align 8
  br label %for.cond.7
for.cond.7:
  %t36 = load i64, ptr %for.i.34, align 8
  %t37 = icmp slt i64 %t36, 5
  br i1 %t37, label %for.body.8, label %for.end.10
for.body.8:
  store i64 %t36, ptr %for.last.i.35, align 8
  %t38 = load i64, ptr %for.last.i.35, align 8
  %t39 = mul nsw i64 %t38, 10 ; archx.proof kind=no-overflow value=%t39 site=arithmetic line=48 detail=*: [0, 4] * [10, 10] => [0, 40] fits i64
  %t40 = load %ArchxVec, ptr %var.stack.33, align 8
  %t41 = extractvalue %ArchxVec %t40, 0
  %t42 = extractvalue %ArchxVec %t40, 1
  %t43 = extractvalue %ArchxVec %t40, 2
  %t44 = icmp slt i64 %t42, 0
  %t45 = sub nsw i64 0, %t42 ; archx.proof kind=range value=%t45 site=arithmetic line=48 detail=ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64
  %t46 = select i1 %t44, i64 %t45, i64 %t42
  %t47 = icmp sge i64 %t41, %t46
  br i1 %t47, label %push.grow.11, label %push.store.12
push.grow.11:
  %t48 = icmp sge i64 %t41, 140737488355328
  br i1 %t48, label %push.oom.13, label %push.calc.14
push.oom.13:
  call void @archx_oom_fail()
  unreachable
push.calc.14:
  %t49 = icmp eq i64 %t46, 0
  %t50 = shl i64 %t46, 1
  %t51 = select i1 %t49, i64 4, i64 %t50
  %t52 = icmp sgt i64 %t51, 140737488355328
  %t53 = select i1 %t52, i64 140737488355328, i64 %t51
  %t54 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t53, i64 8)
  %t55 = extractvalue { i64, i1 } %t54, 0
  %t56 = extractvalue { i64, i1 } %t54, 1
  br i1 %t56, label %mul.oom.15, label %mul.ok.16
mul.oom.15:
  call void @archx_oom_fail()
  unreachable
mul.ok.16:
  %t57 = icmp eq i64 %t55, 0
  %t58 = select i1 %t57, i64 1, i64 %t55
  br i1 %t44, label %push.grow.from_reg.17, label %push.grow.from_heap.18
push.grow.from_reg.17:
  %t59 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t41, i64 8)
  %t60 = extractvalue { i64, i1 } %t59, 0
  %t61 = extractvalue { i64, i1 } %t59, 1
  br i1 %t61, label %mul.oom.19, label %mul.ok.20
mul.oom.19:
  call void @archx_oom_fail()
  unreachable
mul.ok.20:
  %t62 = icmp eq i64 %t60, 0
  %t63 = select i1 %t62, i64 1, i64 %t60
  %t64 = call noalias align 16 ptr @malloc(i64 %t58) ; archx.proof kind=aligned value=%t64 site=allocation line=48 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t65 = icmp eq ptr %t64, null
  br i1 %t65, label %alloc.oom.22, label %alloc.ok.21
alloc.oom.22:
  call void @archx_oom_fail()
  unreachable
alloc.ok.21:
  ; archx.proof kind=noalias value=%t64 site=allocation line=48 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t64 site=allocation line=48 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t66 = icmp sgt i64 %t63, 0
  br i1 %t66, label %push.reg.copy.23, label %push.reg.copied.24
push.reg.copy.23:
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %t64, ptr align 8 %t43, i64 %t63, i1 false)
  br label %push.reg.copied.24
push.reg.copied.24:
  %t67 = insertvalue %ArchxVec poison, i64 %t41, 0
  %t68 = insertvalue %ArchxVec %t67, i64 %t53, 1
  %t69 = insertvalue %ArchxVec %t68, ptr %t64, 2
  store %ArchxVec %t69, ptr %var.stack.33, align 8
  br label %push.store.12
push.grow.from_heap.18:
  %t70 = call align 16 ptr @realloc(ptr %t43, i64 %t58) ; archx.proof kind=aligned value=%t70 site=allocation line=48 detail=realloc preserves the 16-byte Archx allocation alignment (declared align 16)
  %t71 = icmp eq ptr %t70, null
  br i1 %t71, label %realloc.oom.26, label %realloc.ok.25
realloc.oom.26:
  call void @archx_oom_fail()
  unreachable
realloc.ok.25:
  ; archx.proof kind=nonnull value=%t70 site=allocation line=48 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t72 = insertvalue %ArchxVec poison, i64 %t41, 0
  %t73 = insertvalue %ArchxVec %t72, i64 %t53, 1
  %t74 = insertvalue %ArchxVec %t73, ptr %t70, 2
  store %ArchxVec %t74, ptr %var.stack.33, align 8
  br label %push.store.12
push.store.12:
  %t75 = load %ArchxVec, ptr %var.stack.33, align 8
  %t76 = extractvalue %ArchxVec %t75, 2
  %t77 = getelementptr inbounds i64, ptr %t76, i64 %t41
  store i64 %t39, ptr %t77, align 8
  %t78 = add nsw i64 %t41, 1 ; archx.proof kind=loop-bound value=%t78 site=loop-step line=48 detail=live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64
  %t79 = insertvalue %ArchxVec %t75, i64 %t78, 0
  store %ArchxVec %t79, ptr %var.stack.33, align 8
  br label %for.step.9
for.step.9:
  %t80 = load i64, ptr %for.i.34, align 8
  %t81 = add nsw i64 %t80, 1 ; archx.proof kind=loop-bound value=%t81 site=loop-step line=47 detail=for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64
  store i64 %t81, ptr %for.i.34, align 8
  br label %for.cond.7
for.end.10:
  %t82 = load %ArchxVec, ptr %var.stack.33, align 8
  %t83 = extractvalue %ArchxVec %t82, 0
  %t84 = icmp sle i64 %t83, 0
  br i1 %t84, label %pop.empty.28, label %pop.ok.27
pop.empty.28:
  call void @archx_pop_empty_fail()
  unreachable
pop.ok.27:
  %t85 = sub nsw i64 %t83, 1 ; archx.proof kind=range value=%t85 site=arithmetic line=49 detail=pop's empty-check branch guarantees len > 0 and live lengths are <= MAX_ARRAY_LEN; len - 1 fits i64
  %t86 = extractvalue %ArchxVec %t82, 2
  %t87 = getelementptr inbounds i64, ptr %t86, i64 %t85
  %t88 = load i64, ptr %t87, align 8
  %t89 = insertvalue %ArchxVec %t82, i64 %t85, 0
  store %ArchxVec %t89, ptr %var.stack.33, align 8
  %t90 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 %t88)
  %t91 = load %ArchxVec, ptr %var.stack.33, align 8
  %t92 = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)
  %t93 = extractvalue %ArchxVec %t91, 0
  %t94 = extractvalue %ArchxVec %t91, 2
  store i64 0, ptr %print.idx.95, align 8
  br label %print.cond.29
print.cond.29:
  %t96 = load i64, ptr %print.idx.95, align 8
  %t97 = icmp slt i64 %t96, %t93
  br i1 %t97, label %print.body.30, label %print.end.33
print.body.30:
  %t98 = icmp sgt i64 %t96, 0
  br i1 %t98, label %print.sep.31, label %print.elem.32
print.sep.31:
  %t99 = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %print.elem.32
print.elem.32:
  %t100 = getelementptr inbounds i64, ptr %t94, i64 %t96
  %t101 = load i64, ptr %t100, align 8
  %t102 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t101)
  %t103 = add nsw i64 %t96, 1 ; archx.proof kind=loop-bound value=%t103 site=loop-step line=51 detail=list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64
  store i64 %t103, ptr %print.idx.95, align 8
  br label %print.cond.29
print.end.33:
  %t104 = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack)
  %t105 = call noalias align 16 ptr @malloc(i64 32) ; archx.proof kind=aligned value=%t105 site=allocation line=53 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t106 = icmp eq ptr %t105, null
  br i1 %t106, label %alloc.oom.35, label %alloc.ok.34
alloc.oom.35:
  call void @archx_oom_fail()
  unreachable
alloc.ok.34:
  ; archx.proof kind=noalias value=%t105 site=allocation line=53 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t105 site=allocation line=53 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t107 = getelementptr inbounds i64, ptr %t105, i64 0
  store i64 1, ptr %t107, align 8
  %t108 = getelementptr inbounds i64, ptr %t105, i64 1
  store i64 2, ptr %t108, align 8
  %t109 = getelementptr inbounds i64, ptr %t105, i64 2
  store i64 3, ptr %t109, align 8
  %t110 = getelementptr inbounds i64, ptr %t105, i64 3
  store i64 4, ptr %t110, align 8
  %t111 = insertvalue %ArchxVec poison, i64 4, 0
  %t112 = insertvalue %ArchxVec %t111, i64 4, 1
  %t113 = insertvalue %ArchxVec %t112, ptr %t105, 2
  %t114 = call noalias align 16 ptr @malloc(i64 32) ; archx.proof kind=aligned value=%t114 site=allocation line=53 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t115 = icmp eq ptr %t114, null
  br i1 %t115, label %alloc.oom.37, label %alloc.ok.36
alloc.oom.37:
  call void @archx_oom_fail()
  unreachable
alloc.ok.36:
  ; archx.proof kind=noalias value=%t114 site=allocation line=53 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t114 site=allocation line=53 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t116 = getelementptr inbounds i64, ptr %t114, i64 0
  store i64 10, ptr %t116, align 8
  %t117 = getelementptr inbounds i64, ptr %t114, i64 1
  store i64 20, ptr %t117, align 8
  %t118 = getelementptr inbounds i64, ptr %t114, i64 2
  store i64 30, ptr %t118, align 8
  %t119 = getelementptr inbounds i64, ptr %t114, i64 3
  store i64 40, ptr %t119, align 8
  %t120 = insertvalue %ArchxVec poison, i64 4, 0
  %t121 = insertvalue %ArchxVec %t120, i64 4, 1
  %t122 = insertvalue %ArchxVec %t121, ptr %t114, 2
  %t123 = call fastcc i64 @archx_fn_6_arrays_3_dot(%ArchxVec %t113, %ArchxVec %t122)
  %t124 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 %t123)
  %t125 = extractvalue %ArchxVec %t122, 1
  %t126 = icmp sgt i64 %t125, 0
  br i1 %t126, label %drop.vec.free.38, label %drop.vec.done.39
drop.vec.free.38:
  %t127 = extractvalue %ArchxVec %t122, 2
  call void @free(ptr %t127)
  br label %drop.vec.done.39
drop.vec.done.39:
  %t128 = extractvalue %ArchxVec %t113, 1
  %t129 = icmp sgt i64 %t128, 0
  br i1 %t129, label %drop.vec.free.40, label %drop.vec.done.41
drop.vec.free.40:
  %t130 = extractvalue %ArchxVec %t113, 2
  call void @free(ptr %t130)
  br label %drop.vec.done.41
drop.vec.done.41:
  %t131 = call fastcc i64 @archx_fn_6_arrays_11_sieve_count(i64 100)
  %t132 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 %t131)
  %t133 = call fastcc %ArchxStr @archx_fn_6_arrays_8_classify(i64 85)
  store %ArchxStr %t133, ptr %var.grade.134, align 8
  %t135 = load %ArchxStr, ptr %var.grade.134, align 8
  call fastcc void @archx_str_print(%ArchxStr %t135, i1 true)
  %t136 = load %ArchxStr, ptr %var.grade.134, align 8
  %t137 = call fastcc i1 @archx_str_eq(%ArchxStr %t136, %ArchxStr { i64 283467841537, i64 0 })
  %t138 = select i1 %t137, ptr @.str.true, ptr @.str.false
  %t139 = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr %t138)
  %t140 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 5)
  %t141 = load %ArchxVec, ptr %var.stack.33, align 8
  %t142 = extractvalue %ArchxVec %t141, 1
  %t143 = icmp sgt i64 %t142, 0
  br i1 %t143, label %drop.vec.free.42, label %drop.vec.done.43
drop.vec.free.42:
  %t144 = extractvalue %ArchxVec %t141, 2
  call void @free(ptr %t144)
  br label %drop.vec.done.43
drop.vec.done.43:
  %t145 = load %ArchxStr, ptr %var.grade.134, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t145)
  ret i32 0
}

define private fastcc %ArchxVec @archx_vec_clone_i(%ArchxVec %v) {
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
  %t5 = call noalias align 16 ptr @malloc(i64 %t4) ; archx.proof kind=aligned value=%t5 site=allocation line=46 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t6 = icmp eq ptr %t5, null
  br i1 %t6, label %alloc.oom.3, label %alloc.ok.2
alloc.oom.3:
  call void @archx_oom_fail()
  unreachable
alloc.ok.2:
  ; archx.proof kind=noalias value=%t5 site=allocation line=46 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t5 site=allocation line=46 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %t5, ptr nonnull align 1 %src, i64 %t4, i1 false)
  br label %finish
finish:
  %t7 = insertvalue %ArchxVec poison, i64 %len, 0
  %t8 = insertvalue %ArchxVec %t7, i64 %len, 1
  %t9 = insertvalue %ArchxVec %t8, ptr %t5, 2
  ret %ArchxVec %t9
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

define private fastcc i1 @archx_str_eq(%ArchxStr %a, %ArchxStr %b) alwaysinline nounwind {
entry:
  %aw0 = extractvalue %ArchxStr %a, 0
  %bw0 = extractvalue %ArchxStr %b, 0
  %w0_eq = icmp eq i64 %aw0, %bw0
  br i1 %w0_eq, label %chk_len, label %ret_false
chk_len:
  %len = and i64 %aw0, 4294967295
  %aw1 = extractvalue %ArchxStr %a, 1
  %bw1 = extractvalue %ArchxStr %b, 1
  %short = icmp ule i64 %len, 12
  br i1 %short, label %cmp_short, label %cmp_long
cmp_short:
  %eq_s = icmp eq i64 %aw1, %bw1
  ret i1 %eq_s
cmp_long:
  %ap_i = and i64 %aw1, -4
  %bp_i = and i64 %bw1, -4
  %same_ptr = icmp eq i64 %ap_i, %bp_i
  br i1 %same_ptr, label %ret_true, label %do_memcmp
do_memcmp:
  %ap = inttoptr i64 %ap_i to ptr
  %bp = inttoptr i64 %bp_i to ptr
  %ap4 = getelementptr inbounds i8, ptr %ap, i64 4
  %bp4 = getelementptr inbounds i8, ptr %bp, i64 4
  %rem = sub nuw nsw i64 %len, 4 ; archx.proof kind=range value=%rem site=runtime detail=long-string branch proves len > 12 and len <= 2^32-1; len - 4 is non-negative and fits i64
  %mc = call i32 @memcmp(ptr nonnull %ap4, ptr nonnull %bp4, i64 %rem)
  %eq_m = icmp eq i32 %mc, 0
  ret i1 %eq_m
ret_true:
  ret i1 true
ret_false:
  ret i1 false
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

@.err.bounds = private unnamed_addr constant [63 x i8] c"archx runtime panic: index %lld out of bounds for length %lld\0A\00", align 1

define private void @archx_bounds_fail(i64 %idx, i64 %len) cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.bounds, i64 %idx, i64 %len)
  call void @exit(i32 101)
  unreachable
}

@.err.neglen = private unnamed_addr constant [53 x i8] c"archx runtime panic: invalid array/step size (%lld)\0A\00", align 1

define private void @archx_neg_len_fail(i64 %n) cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.neglen, i64 %n)
  call void @exit(i32 101)
  unreachable
}

@.err.pop = private unnamed_addr constant [46 x i8] c"archx runtime panic: pop from an empty array\0A\00", align 1

define private void @archx_pop_empty_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.pop)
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
declare ptr @realloc(ptr, i64) nounwind allocsize(1)
declare void @free(ptr) nounwind
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare i32 @memcmp(ptr nocapture, ptr nocapture, i64) nounwind readonly
declare ptr @memchr(ptr nocapture, i32, i64) nounwind readonly
declare i32 @putchar(i32)
declare void @exit(i32) cold noreturn nounwind
@__archx_any_loc = thread_local global i64 0, align 8


!llvm.module.flags = !{!0, !1, !2, !3}
!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}

!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40, !41}
!4 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"bounds:a[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"7", !"detail", !"for-loop induction variable `i` is bounded by `len(a)`; the array length does not change in the loop body"}
!5 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"bounds:b[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"7", !"detail", !"for-loop induction variable `i` is bounded by `len(b)`; the array length does not change in the loop body"}
!6 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"%t24", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"6", !"detail", !"for-loop step: induction variable `i` is guarded by `i < end` with step 1, so i + 1 <= end <= i64::MAX; step counter increments are non-negative"}
!7 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"bounds:a[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"7", !"detail", !"for-loop induction variable `i` is bounded by `len(a)`; the array length does not change in the loop body"}
!8 = !{!"function", !"archx_fn_6_arrays_3_dot", !"value", !"%t48", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"6", !"detail", !"for-loop slow-path step: induction variable `i` is guarded by `i < end` with step 1; i + 1 fits i64"}
!9 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t4", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"11", !"detail", !"escape analysis proved non-escaping list[bool] repeat with dynamic count does not outlive its frame; the buffer is bump-allocated in the implicit frame region instead of malloc and has no free"}
!10 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t5", !"kind", !"range", !"site", !"arithmetic", !"line", !"11", !"detail", !"emit_repeat_count_check guarantees 0 <= count <= MAX_ARRAY_LEN (2^47), so -count fits i64"}
!11 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t9", !"kind", !"disjoint", !"site", !"region-promote", !"line", !"11", !"detail", !"escape analysis proved binding `is_prime` of type `list[bool]` never escapes its frame; its initializer performed 1 implicit frame-region allocation(s) instead of heap malloc/free"}
!12 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"bounds:is_prime[j]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"20", !"detail", !"for-loop induction variable `j` lies in [0, limit) and array `is_prime` has length `limit`"}
!13 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"bounds:is_prime[i]", !"kind", !"loop-bound", !"site", !"bounds-elided", !"line", !"26", !"detail", !"for-loop induction variable `i` lies in [0, limit) and array `is_prime` has length `limit`"}
!14 = !{!"function", !"archx_fn_6_arrays_11_sieve_count", !"value", !"%t97", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"25", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!15 = !{!"function", !"main", !"value", !"%t1", !"kind", !"aligned", !"site", !"stack-promote", !"line", !"41", !"detail", !"non-escaping list[int] with constant count 4 (32 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage"}
!16 = !{!"function", !"main", !"value", !"bounds:nums[1]", !"kind", !"range", !"site", !"bounds-elided", !"line", !"42", !"detail", !"constant index 1 lies in [0, 4) of known-length array `nums`"}
!17 = !{!"function", !"main", !"value", !"%t26", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"43", !"detail", !"list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64"}
!18 = !{!"function", !"main", !"value", !"%t39", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"48", !"detail", !"*: [0, 4] * [10, 10] => [0, 40] fits i64"}
!19 = !{!"function", !"main", !"value", !"%t45", !"kind", !"range", !"site", !"arithmetic", !"line", !"48", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN] (heap capacity or negative region marker); negation fits i64"}
!20 = !{!"function", !"main", !"value", !"%t64", !"kind", !"aligned", !"site", !"allocation", !"line", !"48", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!21 = !{!"function", !"main", !"value", !"%t64", !"kind", !"noalias", !"site", !"allocation", !"line", !"48", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!22 = !{!"function", !"main", !"value", !"%t64", !"kind", !"nonnull", !"site", !"allocation", !"line", !"48", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!23 = !{!"function", !"main", !"value", !"%t70", !"kind", !"aligned", !"site", !"allocation", !"line", !"48", !"detail", !"realloc preserves the 16-byte Archx allocation alignment (declared align 16)"}
!24 = !{!"function", !"main", !"value", !"%t70", !"kind", !"nonnull", !"site", !"allocation", !"line", !"48", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!25 = !{!"function", !"main", !"value", !"%t78", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"48", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 fits i64"}
!26 = !{!"function", !"main", !"value", !"%t81", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"47", !"detail", !"for-loop step for `i`: positive constant step 1 with i < end and bounded end keeps i + step within i64"}
!27 = !{!"function", !"main", !"value", !"%t85", !"kind", !"range", !"site", !"arithmetic", !"line", !"49", !"detail", !"pop's empty-check branch guarantees len > 0 and live lengths are <= MAX_ARRAY_LEN; len - 1 fits i64"}
!28 = !{!"function", !"main", !"value", !"%t103", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"51", !"detail", !"list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64"}
!29 = !{!"function", !"main", !"value", !"%t105", !"kind", !"aligned", !"site", !"allocation", !"line", !"53", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!30 = !{!"function", !"main", !"value", !"%t105", !"kind", !"noalias", !"site", !"allocation", !"line", !"53", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!31 = !{!"function", !"main", !"value", !"%t105", !"kind", !"nonnull", !"site", !"allocation", !"line", !"53", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!32 = !{!"function", !"main", !"value", !"%t114", !"kind", !"aligned", !"site", !"allocation", !"line", !"53", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!33 = !{!"function", !"main", !"value", !"%t114", !"kind", !"noalias", !"site", !"allocation", !"line", !"53", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!34 = !{!"function", !"main", !"value", !"%t114", !"kind", !"nonnull", !"site", !"allocation", !"line", !"53", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!35 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"aligned", !"site", !"allocation", !"line", !"46", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!36 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"noalias", !"site", !"allocation", !"line", !"46", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!37 = !{!"function", !"archx_vec_clone_i", !"value", !"%t5", !"kind", !"nonnull", !"site", !"allocation", !"line", !"46", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!38 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!39 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!40 = !{!"function", !"archx_str_eq", !"value", !"%rem", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"long-string branch proves len > 12 and len <= 2^32-1; len - 4 is non-negative and fits i64"}
!41 = !{!"function", !"archx_str_print", !"value", !"%bnext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64"}
