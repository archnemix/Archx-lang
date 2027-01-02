; Archx LLVM IR module
source_filename = "collections_dynamic.archx.lang"
; archx.dialect=native version=1 source=directive

%ArchxVec = type { i64, i64, ptr }
%ArchxStr = type { i64, i64 }
%ArchxBig = type { i64, ptr }
%ArchxDictHdr = type { i64, i64, i64, ptr, ptr, ptr, ptr, i64 }
%ArchxAny = type { i64, i64, i64 }
%ArchxRegion = type { ptr, ptr, ptr, ptr }

@.fmt.str = private unnamed_addr constant [4 x i8] c"%s\0A\00", align 1
@.str.true = private unnamed_addr constant [5 x i8] c"true\00", align 1
@.str.false = private unnamed_addr constant [6 x i8] c"false\00", align 1
@.fmt.int.elem = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@.fmt.str.elem = private unnamed_addr constant [3 x i8] c"%s\00", align 1
@.str.none = private unnamed_addr constant [5 x i8] c"None\00", align 1
@.fmt.lbrack = private unnamed_addr constant [2 x i8] c"[\00", align 1
@.fmt.sep = private unnamed_addr constant [3 x i8] c", \00", align 1
@.fmt.rbrack.inline = private unnamed_addr constant [2 x i8] c"]\00", align 1
@.fmt.gprec = private unnamed_addr constant [5 x i8] c"%.*g\00", align 1
@.str.0 = private unnamed_addr constant [14 x i8] c"region score:\00", align 4
@.str.1 = private unnamed_addr constant [14 x i8] c"unique count:\00", align 4
@.str.2 = private unnamed_addr constant [14 x i8] c"middle slice:\00", align 4
@.str.3 = private unnamed_addr constant [15 x i8] c"reversed step:\00", align 4
@.str.4 = private unnamed_addr constant [36 x i8] c"`.append()` requires a `list` value\00", align 4
@.str.5 = private unnamed_addr constant [15 x i8] c"before rebind:\00", align 4
@.str.6 = private unnamed_addr constant [14 x i8] c"after rebind:\00", align 4
@.str.7 = private unnamed_addr constant [14 x i8] c"rebound list:\00", align 4

define internal fastcc %ArchxAny @archx_fn_19_collections_dynamic_13_summarize_tag(%ArchxAny %arg.val) {
entry:
  br label %any.clone.guard.0
any.clone.guard.0:
  %t0 = extractvalue %ArchxAny %arg.val, 0
  %t1 = icmp ugt i64 %t0, 3
  br i1 %t1, label %any.clone.heap.1, label %any.clone.done.2
any.clone.heap.1:
  %t2 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %arg.val)
  br label %any.clone.done.2
any.clone.done.2:
  %t3 = phi %ArchxAny [ %arg.val, %any.clone.guard.0 ], [ %t2, %any.clone.heap.1 ]
  %t4 = call fastcc i1 @archx_any_eq(%ArchxAny %t3, %ArchxAny zeroinitializer)
  %t5 = extractvalue %ArchxAny %t3, 0
  %t6 = icmp ugt i64 %t5, 3
  br i1 %t6, label %any.drop.heap.3, label %any.drop.done.4
any.drop.heap.3:
  call fastcc void @archx_any_drop(%ArchxAny %t3)
  br label %any.drop.done.4
any.drop.done.4:
  br i1 %t4, label %if.then.5, label %if.else.6
if.then.5:
  %t7 = extractvalue %ArchxStr { i64 8390326386350358533, i64 121 }, 0
  %t8 = extractvalue %ArchxStr { i64 8390326386350358533, i64 121 }, 1
  %t9 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t7, 1
  %t10 = insertvalue %ArchxAny %t9, i64 %t8, 2
  ret %ArchxAny %t10
if.else.6:
  %t11 = extractvalue %ArchxAny %arg.val, 0
  %t12 = icmp eq i64 %t11, 2
  %t13 = icmp eq i64 %t11, 8
  %t14 = or i1 %t12, %t13
  br i1 %t14, label %if.then.8, label %if.else.9
if.then.8:
  %t15 = call fastcc %ArchxStr @archx_any_to_str(%ArchxAny %arg.val, ptr null)
  %t16 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr { i64 2915076256066174980, i64 0 }, %ArchxStr %t15, ptr null)
  %t17 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t16, %ArchxStr { i64 176093659137, i64 0 }, ptr null)
  %t18 = extractvalue %ArchxStr %t17, 0
  %t19 = extractvalue %ArchxStr %t17, 1
  %t20 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t18, 1
  %t21 = insertvalue %ArchxAny %t20, i64 %t19, 2
  call fastcc void @archx_str_drop(%ArchxStr %t16)
  call fastcc void @archx_str_drop(%ArchxStr %t15)
  ret %ArchxAny %t21
if.else.9:
  %t22 = extractvalue %ArchxAny %arg.val, 0
  %t23 = icmp eq i64 %t22, 4
  br i1 %t23, label %if.then.11, label %if.else.12
if.then.11:
  %t24 = call fastcc %ArchxStr @archx_any_to_str(%ArchxAny %arg.val, ptr null)
  %t25 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr { i64 2914519946132193284, i64 0 }, %ArchxStr %t24, ptr null)
  %t26 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t25, %ArchxStr { i64 176093659137, i64 0 }, ptr null)
  %t27 = extractvalue %ArchxStr %t26, 0
  %t28 = extractvalue %ArchxStr %t26, 1
  %t29 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t27, 1
  %t30 = insertvalue %ArchxAny %t29, i64 %t28, 2
  call fastcc void @archx_str_drop(%ArchxStr %t25)
  call fastcc void @archx_str_drop(%ArchxStr %t24)
  ret %ArchxAny %t30
if.else.12:
  %t31 = extractvalue %ArchxAny %arg.val, 0
  %t32 = icmp eq i64 %t31, 5
  br i1 %t32, label %if.then.14, label %if.else.15
if.then.14:
  store i64 4294967297, ptr @__archx_any_loc, align 8
  %t33 = call fastcc i64 @archx_any_len(%ArchxAny %arg.val)
  %t34 = call fastcc %ArchxStr @archx_str_from_int(i64 %t33, ptr null)
  %t35 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr { i64 8391166443298750473, i64 263845145640 }, %ArchxStr %t34, ptr null)
  %t36 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t35, %ArchxStr { i64 176093659137, i64 0 }, ptr null)
  %t37 = extractvalue %ArchxStr %t36, 0
  %t38 = extractvalue %ArchxStr %t36, 1
  %t39 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t37, 1
  %t40 = insertvalue %ArchxAny %t39, i64 %t38, 2
  call fastcc void @archx_str_drop(%ArchxStr %t35)
  call fastcc void @archx_str_drop(%ArchxStr %t34)
  ret %ArchxAny %t40
if.else.15:
  br label %if.merge.16
if.merge.16:
  br label %if.merge.13
if.merge.13:
  br label %if.merge.10
if.merge.10:
  br label %if.merge.7
if.merge.7:
  %t41 = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %arg.val)
  %t42 = extractvalue %ArchxStr %t41, 0
  %t43 = extractvalue %ArchxStr %t41, 1
  %t44 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t42, 1
  %t45 = insertvalue %ArchxAny %t44, i64 %t43, 2
  ret %ArchxAny %t45
}

define internal fastcc i64 @archx_fn_19_collections_dynamic_21_count_words_in_region(%ArchxVec %arg.words) {
entry:
  %func.region = alloca %ArchxRegion, align 8
  %var.freq.1 = alloca i64, align 8
  %foreach.idx.4 = alloca i64, align 8
  %var.w.5 = alloca %ArchxStr, align 8
  %var.total.41 = alloca i64, align 8
  %foritems.idx.48 = alloca i64, align 8
  store %ArchxRegion zeroinitializer, ptr %func.region, align 8
  %t0 = call fastcc i64 @archx_dict_new(i64 34359742465, ptr %func.region)
  store i64 %t0, ptr %var.freq.1, align 8
  %t2 = extractvalue %ArchxVec %arg.words, 0
  %t3 = extractvalue %ArchxVec %arg.words, 2
  store i64 0, ptr %foreach.idx.4, align 8
  store %ArchxStr zeroinitializer, ptr %var.w.5, align 8
  br label %foreach.cond.0
foreach.cond.0:
  %t6 = load i64, ptr %foreach.idx.4, align 8
  %t7 = icmp slt i64 %t6, %t2
  br i1 %t7, label %foreach.body.1, label %foreach.end.3
foreach.body.1:
  %t8 = getelementptr inbounds %ArchxStr, ptr %t3, i64 %t6
  %t9 = load %ArchxStr, ptr %t8, align 8
  %t10 = load %ArchxStr, ptr %var.w.5, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t10)
  %t11 = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %t9)
  store %ArchxStr %t11, ptr %var.w.5, align 8
  %t12 = load i64, ptr %var.freq.1, align 8
  %t13 = load %ArchxStr, ptr %var.w.5, align 8
  %t14 = call fastcc i64 @archx_dict_lookup_str(i64 %t12, %ArchxStr %t13)
  %t15 = icmp sge i64 %t14, 0
  br i1 %t15, label %if.then.4, label %if.else.5
if.then.4:
  %t16 = load i64, ptr %var.freq.1, align 8
  %t17 = load %ArchxStr, ptr %var.w.5, align 8
  %t18 = call fastcc i64 @archx_dict_lookup_str(i64 %t16, %ArchxStr %t17)
  %t19 = icmp sge i64 %t18, 0
  br i1 %t19, label %dupd.ok.7, label %dupd.miss.8
dupd.miss.8:
  call void @archx_key_fail()
  unreachable
dupd.ok.7:
  %t20 = and i64 %t16, -4
  %t21 = inttoptr i64 %t20 to ptr
  %t22 = getelementptr inbounds %ArchxDictHdr, ptr %t21, i32 0, i32 6
  %t23 = load ptr, ptr %t22, align 8
  %t24 = getelementptr inbounds i64, ptr %t23, i64 %t18
  %t25 = load i64, ptr %t24, align 8
  %t26 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t25, i64 1)
  %t27 = extractvalue { i64, i1 } %t26, 0
  %t28 = extractvalue { i64, i1 } %t26, 1
  br i1 %t28, label %overflow.add.9, label %overflow.ok.10
overflow.add.9:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.10:
  store i64 %t27, ptr %t24, align 8
  br label %if.merge.6
if.else.5:
  %t29 = load i64, ptr %var.freq.1, align 8
  %t30 = load %ArchxStr, ptr %var.w.5, align 8
  %t31 = call fastcc { i64, i1 } @archx_dict_upsert_str(i64 %t29, %ArchxStr %t30)
  %t32 = extractvalue { i64, i1 } %t31, 0
  %t33 = extractvalue { i64, i1 } %t31, 1
  %t34 = and i64 %t29, -4
  %t35 = inttoptr i64 %t34 to ptr
  %t36 = getelementptr inbounds %ArchxDictHdr, ptr %t35, i32 0, i32 6
  %t37 = load ptr, ptr %t36, align 8
  %t38 = getelementptr inbounds i64, ptr %t37, i64 %t32
  store i64 1, ptr %t38, align 8
  br label %if.merge.6
if.merge.6:
  br label %foreach.step.2
foreach.step.2:
  %t39 = load i64, ptr %foreach.idx.4, align 8
  %t40 = add nsw i64 %t39, 1 ; archx.proof kind=loop-bound value=%t40 site=loop-step line=25 detail=foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64
  store i64 %t40, ptr %foreach.idx.4, align 8
  br label %foreach.cond.0
foreach.end.3:
  store i64 0, ptr %var.total.41, align 8
  %t42 = load i64, ptr %var.freq.1, align 8
  %t43 = and i64 %t42, -4
  %t44 = icmp eq i64 %t43, 0
  br i1 %t44, label %dlen.zero.11, label %dlen.load.12
dlen.zero.11:
  br label %dlen.done.13
dlen.load.12:
  %t45 = inttoptr i64 %t43 to ptr
  %t46 = load i64, ptr %t45, align 8
  br label %dlen.done.13
dlen.done.13:
  %t47 = phi i64 [ 0, %dlen.zero.11 ], [ %t46, %dlen.load.12 ]
  store i64 0, ptr %foritems.idx.48, align 8
  br label %foritems.cond.14
foritems.cond.14:
  %t49 = load i64, ptr %foritems.idx.48, align 8
  %t50 = icmp slt i64 %t49, %t47
  br i1 %t50, label %foritems.body.15, label %foritems.end.17
foritems.body.15:
  %t51 = and i64 %t42, -4
  %t52 = inttoptr i64 %t51 to ptr
  %t53 = getelementptr inbounds %ArchxDictHdr, ptr %t52, i32 0, i32 5
  %t54 = getelementptr inbounds %ArchxDictHdr, ptr %t52, i32 0, i32 6
  %t55 = load ptr, ptr %t53, align 8
  %t56 = load ptr, ptr %t54, align 8
  %t57 = getelementptr inbounds %ArchxStr, ptr %t55, i64 %t49
  %t58 = load %ArchxStr, ptr %t57, align 8
  %t59 = getelementptr inbounds i64, ptr %t56, i64 %t49
  %t60 = load i64, ptr %t59, align 8
  %t61 = extractvalue %ArchxStr %t58, 0
  %t62 = and i64 %t61, 4294967295
  %t63 = icmp sgt i64 %t62, 2
  br i1 %t63, label %if.then.18, label %if.else.19
if.then.18:
  %t64 = load i64, ptr %var.total.41, align 8
  %t65 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t60, i64 10)
  %t66 = extractvalue { i64, i1 } %t65, 0
  %t67 = extractvalue { i64, i1 } %t65, 1
  br i1 %t67, label %overflow.mul.21, label %overflow.ok.22
overflow.mul.21:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.22:
  %t68 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t64, i64 %t66)
  %t69 = extractvalue { i64, i1 } %t68, 0
  %t70 = extractvalue { i64, i1 } %t68, 1
  br i1 %t70, label %overflow.add.23, label %overflow.ok.24
overflow.add.23:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.24:
  store i64 %t69, ptr %var.total.41, align 8
  br label %if.merge.20
if.else.19:
  br label %if.merge.20
if.merge.20:
  br label %foritems.step.16
foritems.step.16:
  %t71 = load i64, ptr %foritems.idx.48, align 8
  %t72 = add nuw nsw i64 %t71, 1 ; archx.proof kind=loop-bound value=%t72 site=loop-step line=31 detail=container iteration index is guarded by `index < len` with len <= MAX_ARRAY_LEN (2^47); index + 1 is non-negative and fits i64
  store i64 %t72, ptr %foritems.idx.48, align 8
  br label %foritems.cond.14
foritems.end.17:
  %t73 = load i64, ptr %var.total.41, align 8
  %t74 = load i64, ptr %var.freq.1, align 8
  call fastcc void @archx_dict_drop_s_i(i64 %t74)
  %t75 = load %ArchxStr, ptr %var.w.5, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t75)
  %t76 = getelementptr inbounds %ArchxRegion, ptr %func.region, i32 0, i32 2
  %t77 = load ptr, ptr %t76, align 8
  call fastcc void @archx_region_release_from(ptr %t77)
  ret i64 %t73
}

define i32 @main(i32 %argc, ptr %argv) {
entry:
  %var.words.12 = alloca %ArchxVec, align 8
  %setctor.i.35 = alloca i64, align 8
  %var.unique_ids.45 = alloca i64, align 8
  %stack.vec.74 = alloca [48 x i8], align 16
  %print.idx.111 = alloca i64, align 8
  %vslice.i.146 = alloca i64, align 8
  %vslice.cur.147 = alloca i64, align 8
  %print.idx.163 = alloca i64, align 8
  %var.hello.232 = alloca i64, align 8
  %any.spec.289 = alloca %ArchxAny, align 8
  %var.name.380 = alloca %ArchxAny, align 8
  %any.spec.399 = alloca %ArchxAny, align 8
  %t0 = call noalias align 16 ptr @malloc(i64 112) ; archx.proof kind=aligned value=%t0 site=allocation line=37 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t1 = icmp eq ptr %t0, null
  br i1 %t1, label %alloc.oom.1, label %alloc.ok.0
alloc.oom.1:
  call void @archx_oom_fail()
  unreachable
alloc.ok.0:
  ; archx.proof kind=noalias value=%t0 site=allocation line=37 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t0 site=allocation line=37 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t2 = getelementptr inbounds %ArchxStr, ptr %t0, i64 0
  store %ArchxStr { i64 7521981563576254469, i64 120 }, ptr %t2, align 8
  %t3 = getelementptr inbounds %ArchxStr, ptr %t0, i64 1
  store %ArchxStr { i64 7236556118896410628, i64 0 }, ptr %t3, align 8
  %t4 = getelementptr inbounds %ArchxStr, ptr %t0, i64 2
  store %ArchxStr { i64 7521981563576254469, i64 120 }, ptr %t4, align 8
  %t5 = getelementptr inbounds %ArchxStr, ptr %t0, i64 3
  store %ArchxStr { i64 7887611008498270212, i64 0 }, ptr %t5, align 8
  %t6 = getelementptr inbounds %ArchxStr, ptr %t0, i64 4
  store %ArchxStr { i64 7526774399186239494, i64 28271 }, ptr %t6, align 8
  %t7 = getelementptr inbounds %ArchxStr, ptr %t0, i64 5
  store %ArchxStr { i64 7521981563576254469, i64 120 }, ptr %t7, align 8
  %t8 = getelementptr inbounds %ArchxStr, ptr %t0, i64 6
  store %ArchxStr { i64 7236556118896410628, i64 0 }, ptr %t8, align 8
  %t9 = insertvalue %ArchxVec poison, i64 7, 0
  %t10 = insertvalue %ArchxVec %t9, i64 7, 1
  %t11 = insertvalue %ArchxVec %t10, ptr %t0, 2
  store %ArchxVec %t11, ptr %var.words.12, align 8
  %t13 = ptrtoint ptr @.str.0 to i64
  %t14 = insertvalue %ArchxStr poison, i64 7595150836884307981, 0
  %t15 = insertvalue %ArchxStr %t14, i64 %t13, 1
  %t16 = load %ArchxVec, ptr %var.words.12, align 8
  %t17 = call fastcc i64 @archx_fn_19_collections_dynamic_21_count_words_in_region(%ArchxVec %t16)
  call fastcc void @archx_str_print(%ArchxStr %t15, i1 false)
  %t18 = call i32 @putchar(i32 32)
  %t19 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t17)
  %t20 = call i32 @putchar(i32 10)
  %t21 = call noalias align 16 ptr @malloc(i64 48) ; archx.proof kind=aligned value=%t21 site=allocation line=40 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t22 = icmp eq ptr %t21, null
  br i1 %t22, label %alloc.oom.3, label %alloc.ok.2
alloc.oom.3:
  call void @archx_oom_fail()
  unreachable
alloc.ok.2:
  ; archx.proof kind=noalias value=%t21 site=allocation line=40 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t21 site=allocation line=40 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t23 = getelementptr inbounds i64, ptr %t21, i64 0
  store i64 42, ptr %t23, align 8
  %t24 = getelementptr inbounds i64, ptr %t21, i64 1
  store i64 7, ptr %t24, align 8
  %t25 = getelementptr inbounds i64, ptr %t21, i64 2
  store i64 42, ptr %t25, align 8
  %t26 = getelementptr inbounds i64, ptr %t21, i64 3
  store i64 19, ptr %t26, align 8
  %t27 = getelementptr inbounds i64, ptr %t21, i64 4
  store i64 7, ptr %t27, align 8
  %t28 = getelementptr inbounds i64, ptr %t21, i64 5
  store i64 99, ptr %t28, align 8
  %t29 = insertvalue %ArchxVec poison, i64 6, 0
  %t30 = insertvalue %ArchxVec %t29, i64 6, 1
  %t31 = insertvalue %ArchxVec %t30, ptr %t21, 2
  %t32 = call fastcc i64 @archx_dict_new(i64 2048, ptr null)
  %t33 = extractvalue %ArchxVec %t31, 0
  %t34 = extractvalue %ArchxVec %t31, 2
  store i64 0, ptr %setctor.i.35, align 8
  br label %setctor.cond.4
setctor.cond.4:
  %t36 = load i64, ptr %setctor.i.35, align 8
  %t37 = icmp slt i64 %t36, %t33
  br i1 %t37, label %setctor.body.5, label %setctor.done.6
setctor.body.5:
  %t38 = getelementptr inbounds i64, ptr %t34, i64 %t36
  %t39 = load i64, ptr %t38, align 8
  %t40 = call fastcc { i64, i1 } @archx_dict_upsert_i64(i64 %t32, i64 %t39)
  %t41 = add nuw nsw i64 %t36, 1 ; archx.proof kind=loop-bound value=%t41 site=loop-step line=40 detail=set-constructor loop index is guarded by i < len and len <= MAX_ARRAY_LEN (2^47); i + 1 is non-negative and fits i64
  store i64 %t41, ptr %setctor.i.35, align 8
  br label %setctor.cond.4
setctor.done.6:
  %t42 = extractvalue %ArchxVec %t31, 1
  %t43 = icmp sgt i64 %t42, 0
  br i1 %t43, label %drop.vec.free.7, label %drop.vec.done.8
drop.vec.free.7:
  %t44 = extractvalue %ArchxVec %t31, 2
  call void @free(ptr %t44)
  br label %drop.vec.done.8
drop.vec.done.8:
  store i64 %t32, ptr %var.unique_ids.45, align 8
  %t46 = load i64, ptr %var.unique_ids.45, align 8
  %t47 = call fastcc { i64, i1 } @archx_dict_upsert_i64(i64 %t46, i64 105)
  %t48 = load i64, ptr %var.unique_ids.45, align 8
  %t49 = call fastcc { i64, i64 } @archx_dict_find_i64(i64 %t48, i64 7)
  %t50 = extractvalue { i64, i64 } %t49, 0
  %t51 = extractvalue { i64, i64 } %t49, 1
  %t52 = icmp sge i64 %t50, 0
  br i1 %t52, label %srem.hit.9, label %srem.miss.10
srem.miss.10:
  br label %srem.done.11
srem.hit.9:
  %t53 = and i64 %t48, -4
  %t54 = inttoptr i64 %t53 to ptr
  call fastcc void @archx_dict_erase_slot(ptr %t54, i64 %t51)
  br label %srem.done.11
srem.done.11:
  %t55 = ptrtoint ptr @.str.1 to i64
  %t56 = insertvalue %ArchxStr poison, i64 8172184447630704653, 0
  %t57 = insertvalue %ArchxStr %t56, i64 %t55, 1
  %t58 = load i64, ptr %var.unique_ids.45, align 8
  %t59 = and i64 %t58, -4
  %t60 = icmp eq i64 %t59, 0
  br i1 %t60, label %dlen.zero.12, label %dlen.load.13
dlen.zero.12:
  br label %dlen.done.14
dlen.load.13:
  %t61 = inttoptr i64 %t59 to ptr
  %t62 = load i64, ptr %t61, align 8
  br label %dlen.done.14
dlen.done.14:
  %t63 = phi i64 [ 0, %dlen.zero.12 ], [ %t62, %dlen.load.13 ]
  %t64 = load i64, ptr %var.unique_ids.45, align 8
  %t65 = call fastcc i64 @archx_dict_lookup_i64(i64 %t64, i64 42)
  %t66 = icmp sge i64 %t65, 0
  call fastcc void @archx_str_print(%ArchxStr %t57, i1 false)
  %t67 = call i32 @putchar(i32 32)
  %t68 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t63)
  %t69 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 2338319730839912455, i64 3813940 }, i1 false)
  %t70 = call i32 @putchar(i32 32)
  %t71 = select i1 %t66, ptr @.str.true, ptr @.str.false
  %t72 = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr %t71)
  %t73 = call i32 @putchar(i32 10)
  %t75 = getelementptr inbounds [48 x i8], ptr %stack.vec.74, i64 0, i64 0
  ; archx.proof kind=aligned value=%t75 site=stack-promote line=46 detail=non-escaping list[int] with constant count 6 (48 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage
  %t76 = getelementptr inbounds i64, ptr %t75, i64 0
  store i64 10, ptr %t76, align 8
  %t77 = getelementptr inbounds i64, ptr %t75, i64 1
  store i64 20, ptr %t77, align 8
  %t78 = getelementptr inbounds i64, ptr %t75, i64 2
  store i64 30, ptr %t78, align 8
  %t79 = getelementptr inbounds i64, ptr %t75, i64 3
  store i64 40, ptr %t79, align 8
  %t80 = getelementptr inbounds i64, ptr %t75, i64 4
  store i64 50, ptr %t80, align 8
  %t81 = getelementptr inbounds i64, ptr %t75, i64 5
  store i64 60, ptr %t81, align 8
  %t82 = insertvalue %ArchxVec poison, i64 6, 0
  %t83 = insertvalue %ArchxVec %t82, i64 -6, 1
  %t84 = insertvalue %ArchxVec %t83, ptr %t75, 2
  %t85 = ptrtoint ptr @.str.2 to i64
  %t86 = insertvalue %ArchxStr poison, i64 7234022818336210957, 0
  %t87 = insertvalue %ArchxStr %t86, i64 %t85, 1
  %t88 = extractvalue %ArchxVec %t84, 0
  %t89 = extractvalue %ArchxVec %t84, 2
  %t90 = call fastcc { i64, i64 } @archx_slice_bounds(i64 %t88, i64 1, i1 true, i64 5, i1 true, i64 1)
  %t91 = extractvalue { i64, i64 } %t90, 0
  %t92 = extractvalue { i64, i64 } %t90, 1
  %t93 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t92, i64 8)
  %t94 = extractvalue { i64, i1 } %t93, 0
  %t95 = extractvalue { i64, i1 } %t93, 1
  br i1 %t95, label %mul.oom.15, label %mul.ok.16
mul.oom.15:
  call void @archx_oom_fail()
  unreachable
mul.ok.16:
  %t96 = icmp eq i64 %t94, 0
  %t97 = select i1 %t96, i64 1, i64 %t94
  %t98 = call noalias align 16 ptr @malloc(i64 %t97) ; archx.proof kind=aligned value=%t98 site=allocation line=47 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t99 = icmp eq ptr %t98, null
  br i1 %t99, label %alloc.oom.18, label %alloc.ok.17
alloc.oom.18:
  call void @archx_oom_fail()
  unreachable
alloc.ok.17:
  ; archx.proof kind=noalias value=%t98 site=allocation line=47 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t98 site=allocation line=47 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t100 = icmp eq i64 %t92, 0
  %t101 = select i1 %t100, i64 1, i64 %t92
  %t102 = icmp sgt i64 %t92, 0
  br i1 %t102, label %vslice.copy.19, label %vslice.done.20
vslice.copy.19:
  %t103 = getelementptr inbounds i64, ptr %t89, i64 %t91
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %t98, ptr nonnull align 1 %t103, i64 %t97, i1 false)
  br label %vslice.done.20
vslice.done.20:
  %t104 = insertvalue %ArchxVec poison, i64 %t92, 0
  %t105 = insertvalue %ArchxVec %t104, i64 %t101, 1
  %t106 = insertvalue %ArchxVec %t105, ptr %t98, 2
  call fastcc void @archx_str_print(%ArchxStr %t87, i1 false)
  %t107 = call i32 @putchar(i32 32)
  %t108 = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)
  %t109 = extractvalue %ArchxVec %t106, 0
  %t110 = extractvalue %ArchxVec %t106, 2
  store i64 0, ptr %print.idx.111, align 8
  br label %print.cond.21
print.cond.21:
  %t112 = load i64, ptr %print.idx.111, align 8
  %t113 = icmp slt i64 %t112, %t109
  br i1 %t113, label %print.body.22, label %print.end.25
print.body.22:
  %t114 = icmp sgt i64 %t112, 0
  br i1 %t114, label %print.sep.23, label %print.elem.24
print.sep.23:
  %t115 = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %print.elem.24
print.elem.24:
  %t116 = getelementptr inbounds i64, ptr %t110, i64 %t112
  %t117 = load i64, ptr %t116, align 8
  %t118 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t117)
  %t119 = add nsw i64 %t112, 1 ; archx.proof kind=loop-bound value=%t119 site=loop-step line=47 detail=list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64
  store i64 %t119, ptr %print.idx.111, align 8
  br label %print.cond.21
print.end.25:
  %t120 = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack.inline)
  %t121 = call i32 @putchar(i32 10)
  %t122 = extractvalue %ArchxVec %t106, 1
  %t123 = icmp sgt i64 %t122, 0
  br i1 %t123, label %drop.vec.free.26, label %drop.vec.done.27
drop.vec.free.26:
  %t124 = extractvalue %ArchxVec %t106, 2
  call void @free(ptr %t124)
  br label %drop.vec.done.27
drop.vec.done.27:
  %t125 = ptrtoint ptr @.str.3 to i64
  %t126 = insertvalue %ArchxStr poison, i64 7311142585383256078, 0
  %t127 = insertvalue %ArchxStr %t126, i64 %t125, 1
  %t128 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 2)
  %t129 = extractvalue { i64, i1 } %t128, 0
  %t130 = extractvalue { i64, i1 } %t128, 1
  br i1 %t130, label %overflow.neg.28, label %overflow.ok.29
overflow.neg.28:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.29:
  %t131 = extractvalue %ArchxVec %t84, 0
  %t132 = extractvalue %ArchxVec %t84, 2
  %t133 = call fastcc { i64, i64 } @archx_slice_bounds(i64 %t131, i64 0, i1 false, i64 0, i1 false, i64 %t129)
  %t134 = extractvalue { i64, i64 } %t133, 0
  %t135 = extractvalue { i64, i64 } %t133, 1
  %t136 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t135, i64 8)
  %t137 = extractvalue { i64, i1 } %t136, 0
  %t138 = extractvalue { i64, i1 } %t136, 1
  br i1 %t138, label %mul.oom.30, label %mul.ok.31
mul.oom.30:
  call void @archx_oom_fail()
  unreachable
mul.ok.31:
  %t139 = icmp eq i64 %t137, 0
  %t140 = select i1 %t139, i64 1, i64 %t137
  %t141 = call noalias align 16 ptr @malloc(i64 %t140) ; archx.proof kind=aligned value=%t141 site=allocation line=48 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t142 = icmp eq ptr %t141, null
  br i1 %t142, label %alloc.oom.33, label %alloc.ok.32
alloc.oom.33:
  call void @archx_oom_fail()
  unreachable
alloc.ok.32:
  ; archx.proof kind=noalias value=%t141 site=allocation line=48 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t141 site=allocation line=48 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t143 = icmp eq i64 %t135, 0
  %t144 = select i1 %t143, i64 1, i64 %t135
  %t145 = icmp sgt i64 %t135, 0
  br i1 %t145, label %vslice.copy.34, label %vslice.done.35
vslice.copy.34:
  store i64 0, ptr %vslice.i.146, align 8
  store i64 %t134, ptr %vslice.cur.147, align 8
  br label %vslice.cond.36
vslice.cond.36:
  %t148 = load i64, ptr %vslice.i.146, align 8
  %t149 = icmp slt i64 %t148, %t135
  br i1 %t149, label %vslice.body.37, label %vslice.done.35
vslice.body.37:
  %t150 = load i64, ptr %vslice.cur.147, align 8
  %t151 = getelementptr inbounds i64, ptr %t132, i64 %t150
  %t152 = load i64, ptr %t151, align 8
  %t153 = getelementptr inbounds i64, ptr %t141, i64 %t148
  store i64 %t152, ptr %t153, align 8
  %t154 = add nuw nsw i64 %t148, 1 ; archx.proof kind=loop-bound value=%t154 site=loop-step line=48 detail=slice copy loop index is guarded by i < cnt and cnt is derived from a live array length <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  %t155 = add i64 %t150, %t129
  store i64 %t154, ptr %vslice.i.146, align 8
  store i64 %t155, ptr %vslice.cur.147, align 8
  br label %vslice.cond.36
vslice.done.35:
  %t156 = insertvalue %ArchxVec poison, i64 %t135, 0
  %t157 = insertvalue %ArchxVec %t156, i64 %t144, 1
  %t158 = insertvalue %ArchxVec %t157, ptr %t141, 2
  call fastcc void @archx_str_print(%ArchxStr %t127, i1 false)
  %t159 = call i32 @putchar(i32 32)
  %t160 = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)
  %t161 = extractvalue %ArchxVec %t158, 0
  %t162 = extractvalue %ArchxVec %t158, 2
  store i64 0, ptr %print.idx.163, align 8
  br label %print.cond.38
print.cond.38:
  %t164 = load i64, ptr %print.idx.163, align 8
  %t165 = icmp slt i64 %t164, %t161
  br i1 %t165, label %print.body.39, label %print.end.42
print.body.39:
  %t166 = icmp sgt i64 %t164, 0
  br i1 %t166, label %print.sep.40, label %print.elem.41
print.sep.40:
  %t167 = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %print.elem.41
print.elem.41:
  %t168 = getelementptr inbounds i64, ptr %t162, i64 %t164
  %t169 = load i64, ptr %t168, align 8
  %t170 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t169)
  %t171 = add nsw i64 %t164, 1 ; archx.proof kind=loop-bound value=%t171 site=loop-step line=48 detail=list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64
  store i64 %t171, ptr %print.idx.163, align 8
  br label %print.cond.38
print.end.42:
  %t172 = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack.inline)
  %t173 = call i32 @putchar(i32 10)
  %t174 = extractvalue %ArchxVec %t158, 1
  %t175 = icmp sgt i64 %t174, 0
  br i1 %t175, label %drop.vec.free.43, label %drop.vec.done.44
drop.vec.free.43:
  %t176 = extractvalue %ArchxVec %t158, 2
  call void @free(ptr %t176)
  br label %drop.vec.done.44
drop.vec.done.44:
  %t177 = call fastcc %ArchxStr @archx_str_slice(%ArchxStr { i64 7521981426137301004, i64 3471773034270305656 }, i64 0, i1 false, i64 5, i1 true, i64 1, ptr null)
  %t178 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 6)
  %t179 = extractvalue { i64, i1 } %t178, 0
  %t180 = extractvalue { i64, i1 } %t178, 1
  br i1 %t180, label %overflow.neg.45, label %overflow.ok.46
overflow.neg.45:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.46:
  %t181 = call fastcc %ArchxStr @archx_str_slice(%ArchxStr { i64 7521981426137301004, i64 3471773034270305656 }, i64 %t179, i1 true, i64 0, i1 false, i64 1, ptr null)
  call fastcc void @archx_str_print(%ArchxStr { i64 7378429389878329351, i64 3831913 }, i1 false)
  %t182 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr %t177, i1 false)
  %t183 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 8318823019187273736, i64 980316009 }, i1 false)
  %t184 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr %t181, i1 false)
  %t185 = call i32 @putchar(i32 10)
  call fastcc void @archx_str_drop(%ArchxStr %t181)
  call fastcc void @archx_str_drop(%ArchxStr %t177)
  %t186 = extractvalue %ArchxStr { i64 7521981426137300997, i64 120 }, 0
  %t187 = extractvalue %ArchxStr { i64 7521981426137300997, i64 120 }, 1
  %t188 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t186, 1
  %t189 = insertvalue %ArchxAny %t188, i64 %t187, 2
  %t190 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 18, 1
  %t191 = extractvalue %ArchxStr { i64 7018690058811080709, i64 108 }, 0
  %t192 = extractvalue %ArchxStr { i64 7018690058811080709, i64 108 }, 1
  %t193 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t191, 1
  %t194 = insertvalue %ArchxAny %t193, i64 %t192, 2
  %t195 = call noalias align 16 ptr @malloc(i64 72) ; archx.proof kind=aligned value=%t195 site=allocation line=53 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t196 = icmp eq ptr %t195, null
  br i1 %t196, label %alloc.oom.48, label %alloc.ok.47
alloc.oom.48:
  call void @archx_oom_fail()
  unreachable
alloc.ok.47:
  ; archx.proof kind=noalias value=%t195 site=allocation line=53 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t195 site=allocation line=53 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t197 = getelementptr inbounds %ArchxAny, ptr %t195, i64 0
  store %ArchxAny %t189, ptr %t197, align 8
  %t198 = getelementptr inbounds %ArchxAny, ptr %t195, i64 1
  store %ArchxAny %t190, ptr %t198, align 8
  %t199 = getelementptr inbounds %ArchxAny, ptr %t195, i64 2
  store %ArchxAny %t194, ptr %t199, align 8
  %t200 = insertvalue %ArchxVec poison, i64 3, 0
  %t201 = insertvalue %ArchxVec %t200, i64 3, 1
  %t202 = insertvalue %ArchxVec %t201, ptr %t195, 2
  %t203 = call fastcc i64 @archx_dict_new(i64 103079219201, ptr null)
  %t204 = call noalias align 16 ptr @malloc(i64 24) ; archx.proof kind=aligned value=%t204 site=allocation line=53 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t205 = icmp eq ptr %t204, null
  br i1 %t205, label %alloc.oom.50, label %alloc.ok.49
alloc.oom.50:
  call void @archx_oom_fail()
  unreachable
alloc.ok.49:
  ; archx.proof kind=noalias value=%t204 site=allocation line=53 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t204 site=allocation line=53 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  store %ArchxVec %t202, ptr %t204, align 8
  %t206 = ptrtoint ptr %t204 to i64
  %t207 = or i64 %t206, 1
  %t208 = insertvalue %ArchxAny { i64 5, i64 0, i64 0 }, i64 %t207, 1
  %t209 = call fastcc { i64, i1 } @archx_dict_upsert_str(i64 %t203, %ArchxStr { i64 7022344801102069764, i64 0 })
  %t210 = extractvalue { i64, i1 } %t209, 0
  %t211 = extractvalue { i64, i1 } %t209, 1
  %t212 = and i64 %t203, -4
  %t213 = inttoptr i64 %t212 to ptr
  %t214 = getelementptr inbounds %ArchxDictHdr, ptr %t213, i32 0, i32 6
  %t215 = load ptr, ptr %t214, align 8
  %t216 = getelementptr inbounds %ArchxAny, ptr %t215, i64 %t210
  br i1 %t211, label %dlit.dropold.51, label %dlit.store.52
dlit.dropold.51:
  %t217 = load %ArchxAny, ptr %t216, align 8
  %t218 = extractvalue %ArchxAny %t217, 0
  %t219 = icmp ugt i64 %t218, 3
  br i1 %t219, label %any.drop.heap.53, label %any.drop.done.54
any.drop.heap.53:
  call fastcc void @archx_any_drop(%ArchxAny %t217)
  br label %any.drop.done.54
any.drop.done.54:
  br label %dlit.store.52
dlit.store.52:
  store %ArchxAny %t208, ptr %t216, align 8
  %t220 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 18, 1
  %t221 = call fastcc { i64, i1 } @archx_dict_upsert_str(i64 %t203, %ArchxStr { i64 28542638957264899, i64 0 })
  %t222 = extractvalue { i64, i1 } %t221, 0
  %t223 = extractvalue { i64, i1 } %t221, 1
  %t224 = and i64 %t203, -4
  %t225 = inttoptr i64 %t224 to ptr
  %t226 = getelementptr inbounds %ArchxDictHdr, ptr %t225, i32 0, i32 6
  %t227 = load ptr, ptr %t226, align 8
  %t228 = getelementptr inbounds %ArchxAny, ptr %t227, i64 %t222
  br i1 %t223, label %dlit.dropold.55, label %dlit.store.56
dlit.dropold.55:
  %t229 = load %ArchxAny, ptr %t228, align 8
  %t230 = extractvalue %ArchxAny %t229, 0
  %t231 = icmp ugt i64 %t230, 3
  br i1 %t231, label %any.drop.heap.57, label %any.drop.done.58
any.drop.heap.57:
  call fastcc void @archx_any_drop(%ArchxAny %t229)
  br label %any.drop.done.58
any.drop.done.58:
  br label %dlit.store.56
dlit.store.56:
  store %ArchxAny %t220, ptr %t228, align 8
  store i64 %t203, ptr %var.hello.232, align 8
  %t233 = load i64, ptr %var.hello.232, align 8
  %t234 = call fastcc i64 @archx_dict_lookup_str(i64 %t233, %ArchxStr { i64 7022344801102069764, i64 0 })
  %t235 = icmp sge i64 %t234, 0
  br i1 %t235, label %dm.ok.59, label %dm.miss.60
dm.miss.60:
  call void @archx_key_fail()
  unreachable
dm.ok.59:
  %t237 = and i64 %t233, -4
  %t238 = inttoptr i64 %t237 to ptr
  %t239 = getelementptr inbounds %ArchxDictHdr, ptr %t238, i32 0, i32 6
  %t240 = load ptr, ptr %t239, align 8
  %t241 = getelementptr inbounds %ArchxAny, ptr %t240, i64 %t234
  %t236 = load %ArchxAny, ptr %t241, align 8
  %t242 = extractvalue %ArchxAny %t236, 0
  %t243 = extractvalue %ArchxAny %t236, 1
  %t244 = icmp eq i64 %t242, 5
  br i1 %t244, label %any.guard.ok.61, label %any.guard.fail.62
any.guard.fail.62:
  store i64 231928233998, ptr @__archx_any_loc, align 8
  call fastcc void @archx_any_fail_static(i64 10, ptr @.str.4, i64 35)
  unreachable
any.guard.ok.61:
  %t245 = extractvalue %ArchxStr { i64 7598805596355166214, i64 25974 }, 0
  %t246 = extractvalue %ArchxStr { i64 7598805596355166214, i64 25974 }, 1
  %t247 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t245, 1
  %t248 = insertvalue %ArchxAny %t247, i64 %t246, 2
  %t249 = and i64 %t243, -4
  %t250 = inttoptr i64 %t249 to ptr
  %t251 = load %ArchxVec, ptr %t250, align 8
  %t252 = extractvalue %ArchxVec %t251, 0
  %t253 = extractvalue %ArchxVec %t251, 1
  %t254 = extractvalue %ArchxVec %t251, 2
  %t255 = icmp slt i64 %t253, 0
  %t256 = sub nsw i64 0, %t253 ; archx.proof kind=range value=%t256 site=arithmetic line=54 detail=ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN]; negating a region marker or heap capacity fits i64
  %t257 = select i1 %t255, i64 %t256, i64 %t253
  %t258 = icmp sge i64 %t252, %t257
  br i1 %t258, label %aapp.grow.63, label %aapp.keep.65
aapp.keep.65:
  br label %aapp.store.64
aapp.grow.63:
  %t259 = icmp eq i64 %t257, 0
  %t260 = shl i64 %t257, 1
  %t261 = select i1 %t259, i64 4, i64 %t260
  %t262 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t261, i64 24)
  %t263 = extractvalue { i64, i1 } %t262, 0
  %t264 = extractvalue { i64, i1 } %t262, 1
  br i1 %t264, label %mul.oom.66, label %mul.ok.67
mul.oom.66:
  call void @archx_oom_fail()
  unreachable
mul.ok.67:
  %t265 = icmp eq i64 %t263, 0
  %t266 = select i1 %t265, i64 1, i64 %t263
  %t267 = call noalias align 16 ptr @malloc(i64 %t266) ; archx.proof kind=aligned value=%t267 site=allocation line=54 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t268 = icmp eq ptr %t267, null
  br i1 %t268, label %alloc.oom.69, label %alloc.ok.68
alloc.oom.69:
  call void @archx_oom_fail()
  unreachable
alloc.ok.68:
  ; archx.proof kind=noalias value=%t267 site=allocation line=54 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t267 site=allocation line=54 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t269 = icmp sgt i64 %t252, 0
  br i1 %t269, label %aapp.cp.70, label %aapp.fr.71
aapp.cp.70:
  %t270 = mul i64 %t252, 24
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %t267, ptr nonnull align 8 %t254, i64 %t270, i1 false)
  br label %aapp.fr.71
aapp.fr.71:
  %t271 = icmp sgt i64 %t253, 0
  br i1 %t271, label %aapp.dofr.73, label %aapp.gdone.72
aapp.dofr.73:
  call void @free(ptr %t254)
  br label %aapp.gdone.72
aapp.gdone.72:
  br label %aapp.store.64
aapp.store.64:
  %t272 = phi ptr [ %t254, %aapp.keep.65 ], [ %t267, %aapp.gdone.72 ]
  %t273 = phi i64 [ %t253, %aapp.keep.65 ], [ %t261, %aapp.gdone.72 ]
  %t274 = getelementptr inbounds %ArchxAny, ptr %t272, i64 %t252
  store %ArchxAny %t248, ptr %t274, align 8
  %t275 = add nuw nsw i64 %t252, 1 ; archx.proof kind=loop-bound value=%t275 site=loop-step line=54 detail=live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 is non-negative and fits i64
  %t276 = insertvalue %ArchxVec poison, i64 %t275, 0
  %t277 = insertvalue %ArchxVec %t276, i64 %t273, 1
  %t278 = insertvalue %ArchxVec %t277, ptr %t272, 2
  store %ArchxVec %t278, ptr %t250, align 8
  %t279 = load i64, ptr %var.hello.232, align 8
  %t280 = call fastcc i64 @archx_dict_lookup_str(i64 %t279, %ArchxStr { i64 28542638957264899, i64 0 })
  %t281 = icmp sge i64 %t280, 0
  br i1 %t281, label %dupd.ok.74, label %dupd.miss.75
dupd.miss.75:
  call void @archx_key_fail()
  unreachable
dupd.ok.74:
  %t282 = and i64 %t279, -4
  %t283 = inttoptr i64 %t282 to ptr
  %t284 = getelementptr inbounds %ArchxDictHdr, ptr %t283, i32 0, i32 6
  %t285 = load ptr, ptr %t284, align 8
  %t286 = getelementptr inbounds %ArchxAny, ptr %t285, i64 %t280
  %t287 = load %ArchxAny, ptr %t286, align 8
  %t288 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 2, 1
  %t290 = extractvalue %ArchxAny %t287, 0
  %t291 = extractvalue %ArchxAny %t288, 0
  %t292 = icmp eq i64 %t290, 2
  %t293 = icmp eq i64 %t291, 2
  %t294 = and i1 %t292, %t293
  br i1 %t294, label %any.spec.int.76, label %any.spec.fltchk.77
any.spec.fltchk.77:
  %t295 = icmp eq i64 %t290, 3
  %t296 = icmp eq i64 %t291, 3
  %t297 = and i1 %t295, %t296
  br i1 %t297, label %any.spec.flt.78, label %any.spec.slow.79
any.spec.int.76:
  %t298 = extractvalue %ArchxAny %t287, 1
  %t299 = extractvalue %ArchxAny %t288, 1
  %t301 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t298, i64 %t299)
  %t300 = extractvalue { i64, i1 } %t301, 0
  %t302 = extractvalue { i64, i1 } %t301, 1
  br i1 %t302, label %any.spec.ovf.81, label %any.spec.intok.82
any.spec.intok.82:
  %t303 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %t300, 1
  store %ArchxAny %t303, ptr %any.spec.289, align 8
  br label %any.spec.merge.80
any.spec.ovf.81:
  br label %any.spec.slow.79
any.spec.flt.78:
  %t304 = extractvalue %ArchxAny %t287, 1
  %t305 = bitcast i64 %t304 to double
  %t306 = extractvalue %ArchxAny %t288, 1
  %t307 = bitcast i64 %t306 to double
  %t308 = fadd double %t305, %t307
  %t309 = bitcast double %t308 to i64
  %t310 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %t309, 1
  store %ArchxAny %t310, ptr %any.spec.289, align 8
  br label %any.spec.merge.80
any.spec.slow.79:
  store i64 236223201281, ptr @__archx_any_loc, align 8
  %t311 = call fastcc %ArchxAny @archx_any_binop(%ArchxAny %t287, %ArchxAny %t288, i64 0, ptr null)
  store %ArchxAny %t311, ptr %any.spec.289, align 8
  br label %any.spec.merge.80
any.spec.merge.80:
  %t312 = load %ArchxAny, ptr %any.spec.289, align 8
  %t313 = extractvalue %ArchxAny %t287, 0
  %t314 = icmp ugt i64 %t313, 3
  br i1 %t314, label %any.drop.heap.83, label %any.drop.done.84
any.drop.heap.83:
  call fastcc void @archx_any_drop(%ArchxAny %t287)
  br label %any.drop.done.84
any.drop.done.84:
  store %ArchxAny %t312, ptr %t286, align 8
  %t315 = extractvalue %ArchxAny %t288, 0
  %t316 = icmp ugt i64 %t315, 3
  br i1 %t316, label %any.drop.heap.85, label %any.drop.done.86
any.drop.heap.85:
  call fastcc void @archx_any_drop(%ArchxAny %t288)
  br label %any.drop.done.86
any.drop.done.86:
  %t317 = load i64, ptr %var.hello.232, align 8
  %t318 = call fastcc i64 @archx_dict_lookup_str(i64 %t317, %ArchxStr { i64 7022344801102069764, i64 0 })
  %t319 = icmp sge i64 %t318, 0
  br i1 %t319, label %dget.ok.87, label %dget.miss.88
dget.miss.88:
  call void @archx_key_fail()
  unreachable
dget.ok.87:
  %t320 = and i64 %t317, -4
  %t321 = inttoptr i64 %t320 to ptr
  %t322 = getelementptr inbounds %ArchxDictHdr, ptr %t321, i32 0, i32 6
  %t323 = load ptr, ptr %t322, align 8
  %t324 = getelementptr inbounds %ArchxAny, ptr %t323, i64 %t318
  %t325 = load %ArchxAny, ptr %t324, align 8
  br label %any.clone.guard.89
any.clone.guard.89:
  %t326 = extractvalue %ArchxAny %t325, 0
  %t327 = icmp ugt i64 %t326, 3
  br i1 %t327, label %any.clone.heap.90, label %any.clone.done.91
any.clone.heap.90:
  %t328 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %t325)
  br label %any.clone.done.91
any.clone.done.91:
  %t329 = phi %ArchxAny [ %t325, %any.clone.guard.89 ], [ %t328, %any.clone.heap.90 ]
  %t330 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 0, 1
  store i64 240518168608, ptr @__archx_any_loc, align 8
  %t331 = call fastcc %ArchxAny @archx_any_get_idx(%ArchxAny %t329, %ArchxAny %t330)
  %t332 = load i64, ptr %var.hello.232, align 8
  %t333 = call fastcc i64 @archx_dict_lookup_str(i64 %t332, %ArchxStr { i64 7022344801102069764, i64 0 })
  %t334 = icmp sge i64 %t333, 0
  br i1 %t334, label %dget.ok.92, label %dget.miss.93
dget.miss.93:
  call void @archx_key_fail()
  unreachable
dget.ok.92:
  %t335 = and i64 %t332, -4
  %t336 = inttoptr i64 %t335 to ptr
  %t337 = getelementptr inbounds %ArchxDictHdr, ptr %t336, i32 0, i32 6
  %t338 = load ptr, ptr %t337, align 8
  %t339 = getelementptr inbounds %ArchxAny, ptr %t338, i64 %t333
  %t340 = load %ArchxAny, ptr %t339, align 8
  br label %any.clone.guard.94
any.clone.guard.94:
  %t341 = extractvalue %ArchxAny %t340, 0
  %t342 = icmp ugt i64 %t341, 3
  br i1 %t342, label %any.clone.heap.95, label %any.clone.done.96
any.clone.heap.95:
  %t343 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %t340)
  br label %any.clone.done.96
any.clone.done.96:
  %t344 = phi %ArchxAny [ %t340, %any.clone.guard.94 ], [ %t343, %any.clone.heap.95 ]
  store i64 240518168623, ptr @__archx_any_loc, align 8
  %t345 = call fastcc i64 @archx_any_len(%ArchxAny %t344)
  %t346 = load i64, ptr %var.hello.232, align 8
  %t347 = call fastcc i64 @archx_dict_lookup_str(i64 %t346, %ArchxStr { i64 28542638957264899, i64 0 })
  %t348 = icmp sge i64 %t347, 0
  br i1 %t348, label %dget.ok.97, label %dget.miss.98
dget.miss.98:
  call void @archx_key_fail()
  unreachable
dget.ok.97:
  %t349 = and i64 %t346, -4
  %t350 = inttoptr i64 %t349 to ptr
  %t351 = getelementptr inbounds %ArchxDictHdr, ptr %t350, i32 0, i32 6
  %t352 = load ptr, ptr %t351, align 8
  %t353 = getelementptr inbounds %ArchxAny, ptr %t352, i64 %t347
  %t354 = load %ArchxAny, ptr %t353, align 8
  br label %any.clone.guard.99
any.clone.guard.99:
  %t355 = extractvalue %ArchxAny %t354, 0
  %t356 = icmp ugt i64 %t355, 3
  br i1 %t356, label %any.clone.heap.100, label %any.clone.done.101
any.clone.heap.100:
  %t357 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %t354)
  br label %any.clone.done.101
any.clone.done.101:
  %t358 = phi %ArchxAny [ %t354, %any.clone.guard.99 ], [ %t357, %any.clone.heap.100 ]
  call fastcc void @archx_str_print(%ArchxStr { i64 7816385761942437896, i64 979657071 }, i1 false)
  %t359 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t331, i1 false, i1 false)
  %t360 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 7882834717102309382, i64 14963 }, i1 false)
  %t361 = call i32 @putchar(i32 32)
  %t362 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t345)
  %t363 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 4207883093157085188, i64 0 }, i1 false)
  %t364 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t358, i1 false, i1 false)
  %t365 = call i32 @putchar(i32 10)
  %t366 = extractvalue %ArchxAny %t358, 0
  %t367 = icmp ugt i64 %t366, 3
  br i1 %t367, label %any.drop.heap.102, label %any.drop.done.103
any.drop.heap.102:
  call fastcc void @archx_any_drop(%ArchxAny %t358)
  br label %any.drop.done.103
any.drop.done.103:
  %t368 = extractvalue %ArchxAny %t344, 0
  %t369 = icmp ugt i64 %t368, 3
  br i1 %t369, label %any.drop.heap.104, label %any.drop.done.105
any.drop.heap.104:
  call fastcc void @archx_any_drop(%ArchxAny %t344)
  br label %any.drop.done.105
any.drop.done.105:
  %t370 = extractvalue %ArchxAny %t331, 0
  %t371 = icmp ugt i64 %t370, 3
  br i1 %t371, label %any.drop.heap.106, label %any.drop.done.107
any.drop.heap.106:
  call fastcc void @archx_any_drop(%ArchxAny %t331)
  br label %any.drop.done.107
any.drop.done.107:
  %t372 = extractvalue %ArchxAny %t330, 0
  %t373 = icmp ugt i64 %t372, 3
  br i1 %t373, label %any.drop.heap.108, label %any.drop.done.109
any.drop.heap.108:
  call fastcc void @archx_any_drop(%ArchxAny %t330)
  br label %any.drop.done.109
any.drop.done.109:
  %t374 = extractvalue %ArchxAny %t329, 0
  %t375 = icmp ugt i64 %t374, 3
  br i1 %t375, label %any.drop.heap.110, label %any.drop.done.111
any.drop.heap.110:
  call fastcc void @archx_any_drop(%ArchxAny %t329)
  br label %any.drop.done.111
any.drop.done.111:
  %t376 = extractvalue %ArchxStr { i64 8458994031421030408, i64 1751215212 }, 0
  %t377 = extractvalue %ArchxStr { i64 8458994031421030408, i64 1751215212 }, 1
  %t378 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t376, 1
  %t379 = insertvalue %ArchxAny %t378, i64 %t377, 2
  store %ArchxAny %t379, ptr %var.name.380, align 8
  %t381 = ptrtoint ptr @.str.5 to i64
  %t382 = insertvalue %ArchxStr poison, i64 8027214857415688206, 0
  %t383 = insertvalue %ArchxStr %t382, i64 %t381, 1
  %t384 = load %ArchxAny, ptr %var.name.380, align 8
  %t385 = call fastcc %ArchxAny @archx_fn_19_collections_dynamic_13_summarize_tag(%ArchxAny %t384)
  call fastcc void @archx_str_print(%ArchxStr %t383, i1 false)
  %t386 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t385, i1 false, i1 false)
  %t387 = call i32 @putchar(i32 10)
  %t388 = extractvalue %ArchxAny %t385, 0
  %t389 = icmp ugt i64 %t388, 3
  br i1 %t389, label %any.drop.heap.112, label %any.drop.done.113
any.drop.heap.112:
  call fastcc void @archx_any_drop(%ArchxAny %t385)
  br label %any.drop.done.113
any.drop.done.113:
  %t390 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 18, 1
  %t391 = load %ArchxAny, ptr %var.name.380, align 8
  %t392 = extractvalue %ArchxAny %t391, 0
  %t393 = icmp ugt i64 %t392, 3
  br i1 %t393, label %any.drop.heap.114, label %any.drop.done.115
any.drop.heap.114:
  call fastcc void @archx_any_drop(%ArchxAny %t391)
  br label %any.drop.done.115
any.drop.done.115:
  store %ArchxAny %t390, ptr %var.name.380, align 8
  %t394 = ptrtoint ptr @.str.6 to i64
  %t395 = insertvalue %ArchxStr poison, i64 7310580661927018509, 0
  %t396 = insertvalue %ArchxStr %t395, i64 %t394, 1
  %t397 = load %ArchxAny, ptr %var.name.380, align 8
  %t398 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 7, 1
  %t400 = extractvalue %ArchxAny %t397, 0
  %t401 = extractvalue %ArchxAny %t398, 0
  %t402 = icmp eq i64 %t400, 2
  %t403 = icmp eq i64 %t401, 2
  %t404 = and i1 %t402, %t403
  br i1 %t404, label %any.spec.int.116, label %any.spec.fltchk.117
any.spec.fltchk.117:
  %t405 = icmp eq i64 %t400, 3
  %t406 = icmp eq i64 %t401, 3
  %t407 = and i1 %t405, %t406
  br i1 %t407, label %any.spec.flt.118, label %any.spec.slow.119
any.spec.int.116:
  %t408 = extractvalue %ArchxAny %t397, 1
  %t409 = extractvalue %ArchxAny %t398, 1
  %t411 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %t408, i64 %t409)
  %t410 = extractvalue { i64, i1 } %t411, 0
  %t412 = extractvalue { i64, i1 } %t411, 1
  br i1 %t412, label %any.spec.ovf.121, label %any.spec.intok.122
any.spec.intok.122:
  %t413 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %t410, 1
  store %ArchxAny %t413, ptr %any.spec.399, align 8
  br label %any.spec.merge.120
any.spec.ovf.121:
  br label %any.spec.slow.119
any.spec.flt.118:
  %t414 = extractvalue %ArchxAny %t397, 1
  %t415 = bitcast i64 %t414 to double
  %t416 = extractvalue %ArchxAny %t398, 1
  %t417 = bitcast i64 %t416 to double
  %t418 = fadd double %t415, %t417
  %t419 = bitcast double %t418 to i64
  %t420 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %t419, 1
  store %ArchxAny %t420, ptr %any.spec.399, align 8
  br label %any.spec.merge.120
any.spec.slow.119:
  store i64 261993005099, ptr @__archx_any_loc, align 8
  %t421 = call fastcc %ArchxAny @archx_any_binop(%ArchxAny %t397, %ArchxAny %t398, i64 0, ptr null)
  store %ArchxAny %t421, ptr %any.spec.399, align 8
  br label %any.spec.merge.120
any.spec.merge.120:
  %t422 = load %ArchxAny, ptr %any.spec.399, align 8
  %t423 = call fastcc %ArchxAny @archx_fn_19_collections_dynamic_13_summarize_tag(%ArchxAny %t422)
  call fastcc void @archx_str_print(%ArchxStr %t396, i1 false)
  %t424 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t423, i1 false, i1 false)
  %t425 = call i32 @putchar(i32 10)
  %t426 = extractvalue %ArchxAny %t423, 0
  %t427 = icmp ugt i64 %t426, 3
  br i1 %t427, label %any.drop.heap.123, label %any.drop.done.124
any.drop.heap.123:
  call fastcc void @archx_any_drop(%ArchxAny %t423)
  br label %any.drop.done.124
any.drop.done.124:
  %t428 = extractvalue %ArchxAny %t422, 0
  %t429 = icmp ugt i64 %t428, 3
  br i1 %t429, label %any.drop.heap.125, label %any.drop.done.126
any.drop.heap.125:
  call fastcc void @archx_any_drop(%ArchxAny %t422)
  br label %any.drop.done.126
any.drop.done.126:
  %t430 = extractvalue %ArchxAny %t398, 0
  %t431 = icmp ugt i64 %t430, 3
  br i1 %t431, label %any.drop.heap.127, label %any.drop.done.128
any.drop.heap.127:
  call fastcc void @archx_any_drop(%ArchxAny %t398)
  br label %any.drop.done.128
any.drop.done.128:
  %t432 = extractvalue %ArchxStr { i64 8243110639908683781, i64 49 }, 0
  %t433 = extractvalue %ArchxStr { i64 8243110639908683781, i64 49 }, 1
  %t434 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t432, 1
  %t435 = insertvalue %ArchxAny %t434, i64 %t433, 2
  %t436 = extractvalue %ArchxStr { i64 8243110639908683781, i64 50 }, 0
  %t437 = extractvalue %ArchxStr { i64 8243110639908683781, i64 50 }, 1
  %t438 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t436, 1
  %t439 = insertvalue %ArchxAny %t438, i64 %t437, 2
  %t440 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 7, 1
  %t441 = call noalias align 16 ptr @malloc(i64 72) ; archx.proof kind=aligned value=%t441 site=allocation line=62 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t442 = icmp eq ptr %t441, null
  br i1 %t442, label %alloc.oom.130, label %alloc.ok.129
alloc.oom.130:
  call void @archx_oom_fail()
  unreachable
alloc.ok.129:
  ; archx.proof kind=noalias value=%t441 site=allocation line=62 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t441 site=allocation line=62 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  %t443 = getelementptr inbounds %ArchxAny, ptr %t441, i64 0
  store %ArchxAny %t435, ptr %t443, align 8
  %t444 = getelementptr inbounds %ArchxAny, ptr %t441, i64 1
  store %ArchxAny %t439, ptr %t444, align 8
  %t445 = getelementptr inbounds %ArchxAny, ptr %t441, i64 2
  store %ArchxAny %t440, ptr %t445, align 8
  %t446 = insertvalue %ArchxVec poison, i64 3, 0
  %t447 = insertvalue %ArchxVec %t446, i64 3, 1
  %t448 = insertvalue %ArchxVec %t447, ptr %t441, 2
  %t449 = call noalias align 16 ptr @malloc(i64 24) ; archx.proof kind=aligned value=%t449 site=allocation line=62 detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t450 = icmp eq ptr %t449, null
  br i1 %t450, label %alloc.oom.132, label %alloc.ok.131
alloc.oom.132:
  call void @archx_oom_fail()
  unreachable
alloc.ok.131:
  ; archx.proof kind=noalias value=%t449 site=allocation line=62 detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t449 site=allocation line=62 detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  store %ArchxVec %t448, ptr %t449, align 8
  %t451 = ptrtoint ptr %t449 to i64
  %t452 = or i64 %t451, 1
  %t453 = insertvalue %ArchxAny { i64 5, i64 0, i64 0 }, i64 %t452, 1
  %t454 = load %ArchxAny, ptr %var.name.380, align 8
  %t455 = extractvalue %ArchxAny %t454, 0
  %t456 = icmp ugt i64 %t455, 3
  br i1 %t456, label %any.drop.heap.133, label %any.drop.done.134
any.drop.heap.133:
  call fastcc void @archx_any_drop(%ArchxAny %t454)
  br label %any.drop.done.134
any.drop.done.134:
  store %ArchxAny %t453, ptr %var.name.380, align 8
  %t457 = ptrtoint ptr @.str.7 to i64
  %t458 = insertvalue %ArchxStr poison, i64 8026089026228322317, 0
  %t459 = insertvalue %ArchxStr %t458, i64 %t457, 1
  %t460 = load %ArchxAny, ptr %var.name.380, align 8
  %t461 = call fastcc %ArchxAny @archx_fn_19_collections_dynamic_13_summarize_tag(%ArchxAny %t460)
  %t462 = load %ArchxAny, ptr %var.name.380, align 8
  %t463 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t464 = extractvalue { i64, i1 } %t463, 0
  %t465 = extractvalue { i64, i1 } %t463, 1
  br i1 %t465, label %overflow.neg.135, label %overflow.ok.136
overflow.neg.135:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.136:
  %t466 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %t464, 1
  store i64 270582939706, ptr @__archx_any_loc, align 8
  %t467 = call fastcc %ArchxAny @archx_any_get_idx(%ArchxAny %t462, %ArchxAny %t466)
  call fastcc void @archx_str_print(%ArchxStr %t459, i1 false)
  %t468 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t461, i1 false, i1 false)
  %t469 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 8391157647205728261, i64 58 }, i1 false)
  %t470 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t467, i1 false, i1 false)
  %t471 = call i32 @putchar(i32 10)
  %t472 = extractvalue %ArchxAny %t467, 0
  %t473 = icmp ugt i64 %t472, 3
  br i1 %t473, label %any.drop.heap.137, label %any.drop.done.138
any.drop.heap.137:
  call fastcc void @archx_any_drop(%ArchxAny %t467)
  br label %any.drop.done.138
any.drop.done.138:
  %t474 = extractvalue %ArchxAny %t466, 0
  %t475 = icmp ugt i64 %t474, 3
  br i1 %t475, label %any.drop.heap.139, label %any.drop.done.140
any.drop.heap.139:
  call fastcc void @archx_any_drop(%ArchxAny %t466)
  br label %any.drop.done.140
any.drop.done.140:
  %t476 = extractvalue %ArchxAny %t461, 0
  %t477 = icmp ugt i64 %t476, 3
  br i1 %t477, label %any.drop.heap.141, label %any.drop.done.142
any.drop.heap.141:
  call fastcc void @archx_any_drop(%ArchxAny %t461)
  br label %any.drop.done.142
any.drop.done.142:
  %t478 = load %ArchxVec, ptr %var.words.12, align 8
  call fastcc void @archx_vec_drop_s(%ArchxVec %t478)
  %t479 = load i64, ptr %var.unique_ids.45, align 8
  call fastcc void @archx_set_drop_i(i64 %t479)
  %t480 = load i64, ptr %var.hello.232, align 8
  call fastcc void @archx_dict_drop_s_y(i64 %t480)
  %t481 = load %ArchxAny, ptr %var.name.380, align 8
  %t482 = extractvalue %ArchxAny %t481, 0
  %t483 = icmp ugt i64 %t482, 3
  br i1 %t483, label %any.drop.heap.143, label %any.drop.done.144
any.drop.heap.143:
  call fastcc void @archx_any_drop(%ArchxAny %t481)
  br label %any.drop.done.144
any.drop.done.144:
  ret i32 0
}

define private fastcc void @archx_dict_drop_s_i(i64 %d) {
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %done, label %body
body:
  %hdr = inttoptr i64 %raw to ptr
  %len = load i64, ptr %hdr, align 8
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %i_slot = alloca i64, align 8
  store i64 0, ptr %i_slot, align 8
  br label %d_cond
d_cond:
  %i = load i64, ptr %i_slot, align 8
  %more = icmp slt i64 %i, %len
  br i1 %more, label %d_elem, label %free_hdr
d_elem:
  %t0 = getelementptr inbounds %ArchxStr, ptr %keys, i64 %i
  %t1 = load %ArchxStr, ptr %t0, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t1)
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  store i64 %inext, ptr %i_slot, align 8
  br label %d_cond
free_hdr:
  %tag = and i64 %d, 3
  %is_heap = icmp eq i64 %tag, 1
  br i1 %is_heap, label %do_free, label %done
do_free:
  call void @free(ptr %ctrl)
  call void @free(ptr %keys)
  call void @free(ptr %vals)
  call void @free(ptr %hdr)
  br label %done
done:
  ret void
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

define private fastcc void @archx_set_drop_i(i64 %d) {
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %done, label %body
body:
  %hdr = inttoptr i64 %raw to ptr
  %len = load i64, ptr %hdr, align 8
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  br label %free_hdr
free_hdr:
  %tag = and i64 %d, 3
  %is_heap = icmp eq i64 %tag, 1
  br i1 %is_heap, label %do_free, label %done
do_free:
  call void @free(ptr %ctrl)
  call void @free(ptr %keys)
  call void @free(ptr %vals)
  call void @free(ptr %hdr)
  br label %done
done:
  ret void
}

define private fastcc void @archx_dict_drop_s_y(i64 %d) {
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %done, label %body
body:
  %hdr = inttoptr i64 %raw to ptr
  %len = load i64, ptr %hdr, align 8
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %i_slot = alloca i64, align 8
  store i64 0, ptr %i_slot, align 8
  br label %d_cond
d_cond:
  %i = load i64, ptr %i_slot, align 8
  %more = icmp slt i64 %i, %len
  br i1 %more, label %d_elem, label %free_hdr
d_elem:
  %t0 = getelementptr inbounds %ArchxStr, ptr %keys, i64 %i
  %t1 = load %ArchxStr, ptr %t0, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t1)
  %t2 = getelementptr inbounds %ArchxAny, ptr %vals, i64 %i
  %t3 = load %ArchxAny, ptr %t2, align 8
  %t4 = extractvalue %ArchxAny %t3, 0
  %t5 = icmp ugt i64 %t4, 3
  br i1 %t5, label %any.drop.heap.0, label %any.drop.done.1
any.drop.heap.0:
  call fastcc void @archx_any_drop(%ArchxAny %t3)
  br label %any.drop.done.1
any.drop.done.1:
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  store i64 %inext, ptr %i_slot, align 8
  br label %d_cond
free_hdr:
  %tag = and i64 %d, 3
  %is_heap = icmp eq i64 %tag, 1
  br i1 %is_heap, label %do_free, label %done
do_free:
  call void @free(ptr %ctrl)
  call void @free(ptr %keys)
  call void @free(ptr %vals)
  call void @free(ptr %hdr)
  br label %done
done:
  ret void
}


define private fastcc void @archx_fn_drop(ptr %env) {
entry:
  %isnull = icmp eq ptr %env, null
  br i1 %isnull, label %done, label %chk
chk:
  %rcp = getelementptr inbounds { i64, ptr, ptr, ptr, i64 }, ptr %env, i32 0, i32 0
  %rc = load i64, ptr %rcp, align 8
  %imm = icmp slt i64 %rc, 0
  br i1 %imm, label %done, label %dec
dec:
  %rc1 = sub i64 %rc, 1
  store i64 %rc1, ptr %rcp, align 8
  %zero = icmp eq i64 %rc1, 0
  br i1 %zero, label %free, label %done
free:
  %dfp = getelementptr inbounds { i64, ptr, ptr, ptr, i64 }, ptr %env, i32 0, i32 3
  %df = load ptr, ptr %dfp, align 8
  %dfnull = icmp eq ptr %df, null
  br i1 %dfnull, label %free_raw, label %call_df
call_df:
  call fastcc void %df(ptr %env)
  br label %done
free_raw:
  call void @free(ptr %env)
  br label %done
done:
  ret void
}

define private fastcc ptr @archx_fn_clone(ptr %env) {
entry:
  %isnull = icmp eq ptr %env, null
  br i1 %isnull, label %ret, label %chk
chk:
  %rcp = getelementptr inbounds { i64, ptr, ptr, ptr, i64 }, ptr %env, i32 0, i32 0
  %rc = load i64, ptr %rcp, align 8
  %imm = icmp slt i64 %rc, 0
  br i1 %imm, label %ret, label %inc
inc:
  %rc1 = add i64 %rc, 1
  store i64 %rc1, ptr %rcp, align 8
  br label %ret
ret:
  ret ptr %env
}
define private fastcc void @archx_vec_drop_y(%ArchxVec %v) nounwind {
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
  %ep = getelementptr inbounds %ArchxAny, ptr %data, i64 %i
  %t0 = load %ArchxAny, ptr %ep, align 8
  %t1 = extractvalue %ArchxAny %t0, 0
  %t2 = icmp ugt i64 %t1, 3
  br i1 %t2, label %any.drop.heap.0, label %any.drop.done.1
any.drop.heap.0:
  call fastcc void @archx_any_drop(%ArchxAny %t0)
  br label %any.drop.done.1
any.drop.done.1:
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

define private fastcc void @archx_dict_drop_y_y(i64 %d) {
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %done, label %body
body:
  %hdr = inttoptr i64 %raw to ptr
  %len = load i64, ptr %hdr, align 8
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %i_slot = alloca i64, align 8
  store i64 0, ptr %i_slot, align 8
  br label %d_cond
d_cond:
  %i = load i64, ptr %i_slot, align 8
  %more = icmp slt i64 %i, %len
  br i1 %more, label %d_elem, label %free_hdr
d_elem:
  %t0 = getelementptr inbounds %ArchxAny, ptr %keys, i64 %i
  %t1 = load %ArchxAny, ptr %t0, align 8
  %t2 = extractvalue %ArchxAny %t1, 0
  %t3 = icmp ugt i64 %t2, 3
  br i1 %t3, label %any.drop.heap.0, label %any.drop.done.1
any.drop.heap.0:
  call fastcc void @archx_any_drop(%ArchxAny %t1)
  br label %any.drop.done.1
any.drop.done.1:
  %t4 = getelementptr inbounds %ArchxAny, ptr %vals, i64 %i
  %t5 = load %ArchxAny, ptr %t4, align 8
  %t6 = extractvalue %ArchxAny %t5, 0
  %t7 = icmp ugt i64 %t6, 3
  br i1 %t7, label %any.drop.heap.2, label %any.drop.done.3
any.drop.heap.2:
  call fastcc void @archx_any_drop(%ArchxAny %t5)
  br label %any.drop.done.3
any.drop.done.3:
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  store i64 %inext, ptr %i_slot, align 8
  br label %d_cond
free_hdr:
  %tag = and i64 %d, 3
  %is_heap = icmp eq i64 %tag, 1
  br i1 %is_heap, label %do_free, label %done
do_free:
  call void @free(ptr %ctrl)
  call void @free(ptr %keys)
  call void @free(ptr %vals)
  call void @free(ptr %hdr)
  br label %done
done:
  ret void
}

define private fastcc void @archx_set_drop_y(i64 %d) {
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %done, label %body
body:
  %hdr = inttoptr i64 %raw to ptr
  %len = load i64, ptr %hdr, align 8
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %i_slot = alloca i64, align 8
  store i64 0, ptr %i_slot, align 8
  br label %d_cond
d_cond:
  %i = load i64, ptr %i_slot, align 8
  %more = icmp slt i64 %i, %len
  br i1 %more, label %d_elem, label %free_hdr
d_elem:
  %t0 = getelementptr inbounds %ArchxAny, ptr %keys, i64 %i
  %t1 = load %ArchxAny, ptr %t0, align 8
  %t2 = extractvalue %ArchxAny %t1, 0
  %t3 = icmp ugt i64 %t2, 3
  br i1 %t3, label %any.drop.heap.0, label %any.drop.done.1
any.drop.heap.0:
  call fastcc void @archx_any_drop(%ArchxAny %t1)
  br label %any.drop.done.1
any.drop.done.1:
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  store i64 %inext, ptr %i_slot, align 8
  br label %d_cond
free_hdr:
  %tag = and i64 %d, 3
  %is_heap = icmp eq i64 %tag, 1
  br i1 %is_heap, label %do_free, label %done
do_free:
  call void @free(ptr %ctrl)
  call void @free(ptr %keys)
  call void @free(ptr %vals)
  call void @free(ptr %hdr)
  br label %done
done:
  ret void
}

define private fastcc %ArchxVec @archx_vec_clone_y(%ArchxVec %v) {
entry:
  %len = extractvalue %ArchxVec %v, 0
  %src = extractvalue %ArchxVec %v, 2
  %empty = icmp sle i64 %len, 0
  br i1 %empty, label %ret.empty, label %alloc
ret.empty:
  ret %ArchxVec zeroinitializer
alloc:
  %t0 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %len, i64 24)
  %t1 = extractvalue { i64, i1 } %t0, 0
  %t2 = extractvalue { i64, i1 } %t0, 1
  br i1 %t2, label %mul.oom.0, label %mul.ok.1
mul.oom.0:
  call void @archx_oom_fail()
  unreachable
mul.ok.1:
  %t3 = icmp eq i64 %t1, 0
  %t4 = select i1 %t3, i64 1, i64 %t1
  %t5 = call noalias align 16 ptr @malloc(i64 %t4) ; archx.proof kind=aligned value=%t5 site=allocation detail=malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)
  %t6 = icmp eq ptr %t5, null
  br i1 %t6, label %alloc.oom.3, label %alloc.ok.2
alloc.oom.3:
  call void @archx_oom_fail()
  unreachable
alloc.ok.2:
  ; archx.proof kind=noalias value=%t5 site=allocation detail=the malloc declaration carries noalias: a fresh allocation does not alias any other live object
  ; archx.proof kind=nonnull value=%t5 site=allocation detail=the null-check branch (`ptr != null`) dominates this block; ptr is nonnull
  br label %loop.pre
loop.pre:
  br label %loop
loop:
  %i = phi i64 [ 0, %loop.pre ], [ %inext, %loop.latch ]
  %sp = getelementptr inbounds %ArchxAny, ptr %src, i64 %i
  %dp = getelementptr inbounds %ArchxAny, ptr %t5, i64 %i
  %t7 = load %ArchxAny, ptr %sp, align 8
  br label %any.clone.guard.4
any.clone.guard.4:
  %t8 = extractvalue %ArchxAny %t7, 0
  %t9 = icmp ugt i64 %t8, 3
  br i1 %t9, label %any.clone.heap.5, label %any.clone.done.6
any.clone.heap.5:
  %t10 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %t7)
  br label %any.clone.done.6
any.clone.done.6:
  %t11 = phi %ArchxAny [ %t7, %any.clone.guard.4 ], [ %t10, %any.clone.heap.5 ]
  store %ArchxAny %t11, ptr %dp, align 8
  br label %loop.latch
loop.latch:
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  %more = icmp slt i64 %inext, %len
  br i1 %more, label %loop, label %finish
finish:
  %t12 = insertvalue %ArchxVec poison, i64 %len, 0
  %t13 = insertvalue %ArchxVec %t12, i64 %len, 1
  %t14 = insertvalue %ArchxVec %t13, ptr %t5, 2
  ret %ArchxVec %t14
}

define private fastcc i64 @archx_dict_clone_y_y(i64 %d) {
entry:
  %dst = call fastcc i64 @archx_dict_new(i64 103079221250, ptr null)
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %done, label %init
init:
  %hdr = inttoptr i64 %raw to ptr
  %len = load i64, ptr %hdr, align 8
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %i_slot = alloca i64, align 8
  store i64 0, ptr %i_slot, align 8
  br label %c_cond
c_cond:
  %i = load i64, ptr %i_slot, align 8
  %more = icmp slt i64 %i, %len
  br i1 %more, label %c_body, label %done
c_body:
  %t0 = getelementptr inbounds %ArchxAny, ptr %keys, i64 %i
  %t1 = load %ArchxAny, ptr %t0, align 8
  %t2 = call fastcc { i64, i1 } @archx_dict_upsert_any(i64 %dst, %ArchxAny %t1)
  %t3 = extractvalue { i64, i1 } %t2, 0
  %t4 = getelementptr inbounds %ArchxAny, ptr %vals, i64 %i
  %t5 = load %ArchxAny, ptr %t4, align 8
  br label %any.clone.guard.0
any.clone.guard.0:
  %t6 = extractvalue %ArchxAny %t5, 0
  %t7 = icmp ugt i64 %t6, 3
  br i1 %t7, label %any.clone.heap.1, label %any.clone.done.2
any.clone.heap.1:
  %t8 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %t5)
  br label %any.clone.done.2
any.clone.done.2:
  %t9 = phi %ArchxAny [ %t5, %any.clone.guard.0 ], [ %t8, %any.clone.heap.1 ]
  %t10 = and i64 %dst, -4
  %t11 = inttoptr i64 %t10 to ptr
  %t12 = getelementptr inbounds %ArchxDictHdr, ptr %t11, i32 0, i32 6
  %t13 = load ptr, ptr %t12, align 8
  %t14 = getelementptr inbounds %ArchxAny, ptr %t13, i64 %t3
  store %ArchxAny %t9, ptr %t14, align 8
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  store i64 %inext, ptr %i_slot, align 8
  br label %c_cond
done:
  ret i64 %dst
}

define private fastcc i64 @archx_set_clone_y(i64 %d) {
entry:
  %dst = call fastcc i64 @archx_dict_new(i64 6146, ptr null)
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %done, label %init
init:
  %hdr = inttoptr i64 %raw to ptr
  %len = load i64, ptr %hdr, align 8
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %i_slot = alloca i64, align 8
  store i64 0, ptr %i_slot, align 8
  br label %c_cond
c_cond:
  %i = load i64, ptr %i_slot, align 8
  %more = icmp slt i64 %i, %len
  br i1 %more, label %c_body, label %done
c_body:
  %t0 = getelementptr inbounds %ArchxAny, ptr %keys, i64 %i
  %t1 = load %ArchxAny, ptr %t0, align 8
  %t2 = call fastcc { i64, i1 } @archx_dict_upsert_any(i64 %dst, %ArchxAny %t1)
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=loop-step detail=dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64
  store i64 %inext, ptr %i_slot, align 8
  br label %c_cond
done:
  ret i64 %dst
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
declare noalias ptr @calloc(i64, i64) nounwind allocsize(0, 1)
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


define private fastcc void @archx_print_float(double %x, i1 %nl) {
entry:
  %buf = alloca [64 x i8], align 8
  %len = call fastcc i64 @archx_fmt_float_buf(double %x, ptr %buf)
  %fmt = select i1 %nl, ptr @.fmt.str, ptr @.fmt.str.elem
  %r = call i32 (ptr, ...) @printf(ptr %fmt, ptr nonnull %buf)
  ret void
}


define private fastcc %ArchxStr @archx_str_from_float(double %x, ptr %reg) {
entry:
  %buf = alloca [64 x i8], align 8
  %len = call fastcc i64 @archx_fmt_float_buf(double %x, ptr %buf)
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %buf, i64 %len, ptr %reg)
  ret %ArchxStr %s
}


; AX-069: exact `int` vs `float` ordering (CPython compares the mathematical values, not the
; rounded doubles): returns -1 if n < f, 0 if equal, 1 if n > f, 2 if either is NaN. For
; |f| < 2^63 the double's truncation fits an i64; above that every integral double is larger
; than any i64, and below -2^63 every one is smaller. No UB: fptosi only runs after the range
; check, and the fraction is tested by comparing f against the exact integer cast back.
define private fastcc i64 @archx_cmp_i64_f64(i64 %n, double %f) nounwind {
entry:
  %unord = fcmp uno double %f, %f
  br i1 %unord, label %ret2, label %chk_inf
chk_inf:
  %bits = bitcast double %f to i64
  %absb = and i64 %bits, 9223372036854775807
  %isinf = icmp eq i64 %absb, 9218868437227405312
  br i1 %isinf, label %infcase, label %chk_hi
infcase:
  %neg = icmp slt i64 %bits, 0
  %ri = select i1 %neg, i64 1, i64 -1
  ret i64 %ri
chk_hi:
  %hi = fcmp oge double %f, 0x43E0000000000000
  br i1 %hi, label %retm1, label %chk_lo
chk_lo:
  %lo = fcmp olt double %f, 0xC3E0000000000000
  br i1 %lo, label %ret1, label %norm
norm:
  %it = fptosi double %f to i64
  %lt = icmp slt i64 %n, %it
  br i1 %lt, label %retm1, label %gtc
gtc:
  %gt = icmp sgt i64 %n, %it
  br i1 %gt, label %ret1, label %eqc
eqc:
  %fb = sitofp i64 %it to double
  %fgt = fcmp ogt double %f, %fb
  br i1 %fgt, label %retm1, label %flt
flt:
  %flt2 = fcmp olt double %f, %fb
  br i1 %flt2, label %ret1, label %ret0
ret2:
  ret i64 2
retm1:
  ret i64 -1
ret1:
  ret i64 1
ret0:
  ret i64 0
}


; AX-069: exact `int / int` -> correctly rounded double for large operands. |a|,|b| <= 2^63
; are treated as unsigned magnitudes; the 53-bit quotient is produced by exact bitwise long
; division (never by rounding operands to double first), and the remainder decides the
; round-to-nearest-even increment. 0 / -b preserves the sign of zero. b is never 0 here.
define private fastcc double @archx_i64_div_to_f64(i64 %a, i64 %b) nounwind {
entry:
  %aneg = icmp slt i64 %a, 0
  %bneg = icmp slt i64 %b, 0
  %sign = xor i1 %aneg, %bneg
  %amag0 = sub i64 0, %a
  %amag = select i1 %aneg, i64 %amag0, i64 %a
  %bmag0 = sub i64 0, %b
  %bmag = select i1 %bneg, i64 %bmag0, i64 %b
  %iszero = icmp eq i64 %amag, 0
  br i1 %iszero, label %retzero, label %nz
retzero:
  %zb = select i1 %sign, i64 -9223372036854775808, i64 0
  %zd = bitcast i64 %zb to double
  ret double %zd
nz:
  %lza = call i64 @llvm.ctlz.i64(i64 %amag, i1 false)
  %la = sub i64 64, %lza
  %lzb = call i64 @llvm.ctlz.i64(i64 %bmag, i1 false)
  %lb = sub i64 64, %lzb
  %e0 = sub i64 %la, %lb
  %e0neg = icmp slt i64 %e0, 0
  br i1 %e0neg, label %cmp_neg, label %cmp_pos
cmp_pos:
  %bsh = shl i64 %bmag, %e0
  %ltp = icmp ult i64 %amag, %bsh
  br i1 %ltp, label %dec_e, label %have_e
cmp_neg:
  %ne = sub i64 0, %e0
  %ash = shl i64 %amag, %ne
  %ltn = icmp ult i64 %ash, %bmag
  br i1 %ltn, label %dec_e, label %have_e
dec_e:
  %e1 = sub i64 %e0, 1
  br label %have_e
have_e:
  %e = phi i64 [ %e0, %cmp_pos ], [ %e0, %cmp_neg ], [ %e1, %dec_e ]
  %s = sub i64 52, %e
  %sneg = icmp slt i64 %s, 0
  br i1 %sneg, label %small_den, label %big_num
small_den:
  %ns = sub i64 0, %s
  %den = shl i64 %bmag, %ns
  %qs = udiv i64 %amag, %den
  %rs = urem i64 %amag, %den
  br label %rounding
big_num:
  %s_ge64 = icmp sge i64 %s, 64
  br i1 %s_ge64, label %num_hi_only, label %num_split
num_split:
  %s_zero = icmp eq i64 %s, 0
  %loA = shl i64 %amag, %s
  br i1 %s_zero, label %num_s0, label %num_snz
num_s0:
  %s0_hi = phi i64 [ 0, %num_split ]
  br label %num_ready
num_snz:
  %inv = sub i64 64, %s
  %hiA = lshr i64 %amag, %inv
  br label %num_ready
num_hi_only:
  %hs = sub i64 %s, 64
  %hiB = shl i64 %amag, %hs
  br label %num_ready
num_ready:
  %nhi = phi i64 [ %s0_hi, %num_s0 ], [ %hiA, %num_snz ], [ %hiB, %num_hi_only ]
  %nlo = phi i64 [ %amag, %num_s0 ], [ %loA, %num_snz ], [ 0, %num_hi_only ]
  %hi_nz = icmp ne i64 %nhi, 0
  br i1 %hi_nz, label %msb_hi, label %msb_lo
msb_hi:
  %hz = call i64 @llvm.ctlz.i64(i64 %nhi, i1 false)
  %mh = sub i64 63, %hz
  %msb_h = add i64 %mh, 64
  br label %div_init
msb_lo:
  %lz = call i64 @llvm.ctlz.i64(i64 %nlo, i1 false)
  %msb_l = sub i64 63, %lz
  br label %div_init
div_init:
  %msb = phi i64 [ %msb_h, %msb_hi ], [ %msb_l, %msb_lo ]
  %qslot = alloca i64, align 8
  %rslot = alloca i64, align 8
  %islot = alloca i64, align 8
  store i64 0, ptr %qslot, align 8
  store i64 0, ptr %rslot, align 8
  store i64 %msb, ptr %islot, align 8
  br label %dloop
dloop:
  %iv = load i64, ptr %islot, align 8
  %ivneg = icmp slt i64 %iv, 0
  br i1 %ivneg, label %ddone, label %dbody
dbody:
  %in_lo = icmp ult i64 %iv, 64
  br i1 %in_lo, label %bit_lo, label %bit_hi
bit_lo:
  %bl = lshr i64 %nlo, %iv
  %bl1 = and i64 %bl, 1
  br label %bit_got
bit_hi:
  %bhv = sub i64 %iv, 64
  %bh = lshr i64 %nhi, %bhv
  %bh1 = and i64 %bh, 1
  br label %bit_got
bit_got:
  %bit = phi i64 [ %bl1, %bit_lo ], [ %bh1, %bit_hi ]
  %rv = load i64, ptr %rslot, align 8
  %rshift = shl i64 %rv, 1
  %rnew = or i64 %rshift, %bit
  %ge = icmp uge i64 %rnew, %bmag
  %rsub = sub i64 %rnew, %bmag
  %rnext = select i1 %ge, i64 %rsub, i64 %rnew
  store i64 %rnext, ptr %rslot, align 8
  %qold = load i64, ptr %qslot, align 8
  %qsh = shl i64 %qold, 1
  %qbit = zext i1 %ge to i64
  %qnew = or i64 %qsh, %qbit
  store i64 %qnew, ptr %qslot, align 8
  %iv1 = sub i64 %iv, 1
  store i64 %iv1, ptr %islot, align 8
  br label %dloop
ddone:
  %qb = load i64, ptr %qslot, align 8
  %rb = load i64, ptr %rslot, align 8
  br label %rounding
rounding:
  %q = phi i64 [ %qs, %small_den ], [ %qb, %ddone ]
  %r = phi i64 [ %rs, %small_den ], [ %rb, %ddone ]
  %denom = phi i64 [ %den, %small_den ], [ %bmag, %ddone ]
  %r2 = shl i64 %r, 1
  %r2gt = icmp ugt i64 %r2, %denom
  %r2eq = icmp eq i64 %r2, %denom
  %qodd0 = and i64 %q, 1
  %qodd = icmp ne i64 %qodd0, 0
  %tieup = and i1 %r2eq, %qodd
  %up = or i1 %r2gt, %tieup
  %up64 = zext i1 %up to i64
  %m = add i64 %q, %up64
  %carry = icmp eq i64 %m, 9007199254740992
  br i1 %carry, label %carry_e, label %no_carry_e
carry_e:
  %e2 = add i64 %e, 1
  br label %assemble_div
no_carry_e:
  br label %assemble_div
assemble_div:
  %ef = phi i64 [ %e2, %carry_e ], [ %e, %no_carry_e ]
  %mf = phi i64 [ 4503599627370496, %carry_e ], [ %m, %no_carry_e ]
  %expf = add i64 %ef, 1023
  %frac = and i64 %mf, 4503599627370495
  %expsh = shl i64 %expf, 52
  %magb = or i64 %expsh, %frac
  %sgnb = select i1 %sign, i64 -9223372036854775808, i64 0
  %bits = or i64 %magb, %sgnb
  %res = bitcast i64 %bits to double
  ret double %res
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


define private fastcc %ArchxStr @archx_str_byte_at(%ArchxStr %s, i64 %idx) {
entry:
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %s, 0
  %len = and i64 %w0, 4294967295
  ; AX-028: a runtime-computed negative index wraps like a constant one (CPython parity);
  ; the compat code-point unit lives in @archx_str_cp_at, this helper stays byte-unit.
  %neg = icmp slt i64 %idx, 0
  %adj = add i64 %idx, %len
  %ei = select i1 %neg, i64 %adj, i64 %idx
  %oob = icmp uge i64 %ei, %len
  br i1 %oob, label %fail, label %ok
fail:
  call void @archx_bounds_fail(i64 %idx, i64 %len)
  unreachable
ok:
  %w1 = extractvalue %ArchxStr %s, 1
  %short = icmp ule i64 %len, 12
  br i1 %short, label %mat_short, label %mat_long
mat_short:
  %p4 = lshr i64 %w0, 32
  %p4_32 = trunc i64 %p4 to i32
  store i32 %p4_32, ptr %tmp, align 4
  %tmp4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %tmp4, align 4
  br label %load_b
mat_long:
  %raw = and i64 %w1, -4
  %lptr = inttoptr i64 %raw to ptr
  br label %load_b
load_b:
  %base = phi ptr [ %tmp, %mat_short ], [ %lptr, %mat_long ]
  %bp = getelementptr inbounds i8, ptr %base, i64 %ei
  %b8 = load i8, ptr %bp, align 1
  %b64 = zext i8 %b8 to i64
  %sh = shl nuw i64 %b64, 32 ; archx.proof kind=range value=%sh site=runtime detail=archx_str_byte_at: zero-extended small prefix/byte shifted left 32 fits u64/i64
  %rw0 = or i64 %sh, 1
  %rs0 = insertvalue %ArchxStr poison, i64 %rw0, 0
  %rs1 = insertvalue %ArchxStr %rs0, i64 0, 1
  ret %ArchxStr %rs1
}




define private fastcc %ArchxStr @archx_str_repeat(%ArchxStr %s, i64 %n, ptr %reg) {
entry:
  %tmp = alloca [12 x i8], align 4
  %sbuf = alloca [64 x i8], align 8
  %nonpos = icmp sle i64 %n, 0
  br i1 %nonpos, label %ret_empty, label %chk_slen
ret_empty:
  ret %ArchxStr zeroinitializer
chk_slen:
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %slen = and i64 %w0, 4294967295
  %sz = icmp eq i64 %slen, 0
  br i1 %sz, label %ret_empty, label %calc_tot
calc_tot:
  %max_n = udiv i64 2147483647, %slen
  %ovf = icmp ugt i64 %n, %max_n
  br i1 %ovf, label %oom, label %mat
oom:
  call void @archx_oom_fail()
  unreachable
mat:
  %tot = mul nuw nsw i64 %slen, %n ; archx.proof kind=no-overflow value=%tot site=runtime detail=length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot
  %short = icmp ule i64 %slen, 12
  br i1 %short, label %mat_s, label %mat_l
mat_s:
  %p4 = lshr i64 %w0, 32
  %p32 = trunc i64 %p4 to i32
  store i32 %p32, ptr %tmp, align 4
  %t4 = getelementptr inbounds i8, ptr %tmp, i64 4
  store i64 %w1, ptr %t4, align 4
  br label %alloc_buf
mat_l:
  %raw = and i64 %w1, -4
  %lp = inttoptr i64 %raw to ptr
  br label %alloc_buf
alloc_buf:
  %src = phi ptr [ %tmp, %mat_s ], [ %lp, %mat_l ]
  %fits = icmp ule i64 %tot, 64
  br i1 %fits, label %use_stack, label %use_heap
use_stack:
  br label %loop_pre
use_heap:
  %hp = call noalias ptr @malloc(i64 %tot)
  %hn = icmp eq ptr %hp, null
  br i1 %hn, label %oom, label %loop_pre
loop_pre:
  %dst = phi ptr [ %sbuf, %use_stack ], [ %hp, %use_heap ]
  %on_heap = phi i1 [ false, %use_stack ], [ true, %use_heap ]
  br label %loop
loop:
  %k = phi i64 [ 0, %loop_pre ], [ %knext, %loop ]
  %off = mul nuw nsw i64 %k, %slen ; archx.proof kind=no-overflow value=%off site=runtime detail=length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot
  %dp = getelementptr inbounds i8, ptr %dst, i64 %off
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dp, ptr nonnull align 1 %src, i64 %slen, i1 false)
  %knext = add nuw nsw i64 %k, 1 ; archx.proof kind=no-overflow value=%knext site=runtime detail=length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot
  %more = icmp slt i64 %knext, %n
  br i1 %more, label %loop, label %finish
finish:
  %res = call fastcc %ArchxStr @archx_str_from_slice(ptr nonnull %dst, i64 %tot, ptr %reg)
  br i1 %on_heap, label %do_free, label %done
do_free:
  call void @free(ptr %dst)
  br label %done
done:
  ret %ArchxStr %res
}



@.err.zstep = private unnamed_addr constant [63 x i8] c"archx runtime panic: `range()` step argument must not be zero\0A\00", align 1

define private void @archx_zero_step_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.zstep)
  call void @exit(i32 101)
  unreachable
}

declare i32 @sprintf(ptr nocapture writeonly, ptr nocapture readonly, ...) nounwind
declare i32 @snprintf(ptr, i64, ptr, ...) nounwind
declare double @strtod(ptr nocapture readonly, ptr nocapture writeonly) nounwind
declare double @pow(double, double) nounwind nobuiltin
declare double @llvm.floor.f64(double) nounwind readnone speculatable
@__archx_any_loc = linkonce_odr thread_local global i64 0, align 8


define private fastcc { i64, i64 } @archx_slice_bounds(i64 %len, i64 %start, i1 %has_start, i64 %stop, i1 %has_stop, i64 %step) {
entry:
  %z = icmp eq i64 %step, 0
  br i1 %z, label %zero_step, label %chk_dir
zero_step:
  call void @archx_zero_step_fail()
  unreachable
chk_dir:
  %pos = icmp sgt i64 %step, 0
  br i1 %pos, label %pos_step, label %neg_step

pos_step:
  br i1 %has_start, label %ps_has, label %ps_def
ps_def:
  br label %ps_done
ps_has:
  %ps_neg = icmp slt i64 %start, 0
  %ps_adj = add i64 %start, %len
  %ps_s0 = select i1 %ps_neg, i64 %ps_adj, i64 %start
  %ps_lt0 = icmp slt i64 %ps_s0, 0
  %ps_s1 = select i1 %ps_lt0, i64 0, i64 %ps_s0
  %ps_gtl = icmp sgt i64 %ps_s1, %len
  %ps_s2 = select i1 %ps_gtl, i64 %len, i64 %ps_s1
  br label %ps_done
ps_done:
  %s_pos = phi i64 [ 0, %ps_def ], [ %ps_s2, %ps_has ]
  br i1 %has_stop, label %pe_has, label %pe_def
pe_def:
  br label %pe_done
pe_has:
  %pe_neg = icmp slt i64 %stop, 0
  %pe_adj = add i64 %stop, %len
  %pe_e0 = select i1 %pe_neg, i64 %pe_adj, i64 %stop
  %pe_lt0 = icmp slt i64 %pe_e0, 0
  %pe_e1 = select i1 %pe_lt0, i64 0, i64 %pe_e0
  %pe_gtl = icmp sgt i64 %pe_e1, %len
  %pe_e2 = select i1 %pe_gtl, i64 %len, i64 %pe_e1
  br label %pe_done
pe_done:
  %e_pos = phi i64 [ %len, %pe_def ], [ %pe_e2, %pe_has ]
  %p_has_cnt = icmp sgt i64 %e_pos, %s_pos
  br i1 %p_has_cnt, label %p_calc, label %p_empty
p_calc:
  %p_diff = sub i64 %e_pos, %s_pos
  %p_dm1 = sub i64 %p_diff, 1
  %p_div = sdiv i64 %p_dm1, %step
  %p_cnt = add i64 %p_div, 1
  br label %finish
p_empty:
  br label %finish

neg_step:
  %len_m1 = sub i64 %len, 1
  br i1 %has_start, label %ns_has, label %ns_def
ns_def:
  br label %ns_done
ns_has:
  %ns_neg = icmp slt i64 %start, 0
  %ns_adj = add i64 %start, %len
  %ns_s0 = select i1 %ns_neg, i64 %ns_adj, i64 %start
  %ns_lt0 = icmp slt i64 %ns_s0, 0
  %ns_s1 = select i1 %ns_lt0, i64 -1, i64 %ns_s0
  %ns_gel = icmp sge i64 %ns_s1, %len
  %ns_s2 = select i1 %ns_gel, i64 %len_m1, i64 %ns_s1
  br label %ns_done
ns_done:
  %s_neg = phi i64 [ %len_m1, %ns_def ], [ %ns_s2, %ns_has ]
  br i1 %has_stop, label %ne_has, label %ne_def
ne_def:
  br label %ne_done
ne_has:
  %ne_neg = icmp slt i64 %stop, 0
  %ne_adj = add i64 %stop, %len
  %ne_e0 = select i1 %ne_neg, i64 %ne_adj, i64 %stop
  %ne_lt0 = icmp slt i64 %ne_e0, 0
  %ne_e1 = select i1 %ne_lt0, i64 -1, i64 %ne_e0
  %ne_gel = icmp sge i64 %ne_e1, %len
  %ne_e2 = select i1 %ne_gel, i64 %len_m1, i64 %ne_e1
  br label %ne_done
ne_done:
  %e_neg = phi i64 [ -1, %ne_def ], [ %ne_e2, %ne_has ]
  %n_has_cnt = icmp sgt i64 %s_neg, %e_neg
  br i1 %n_has_cnt, label %n_calc, label %n_empty
n_calc:
  %n_diff = sub i64 %s_neg, %e_neg
  %n_dm1 = sub i64 %n_diff, 1
  %abs_step = sub i64 0, %step
  %n_div = udiv i64 %n_dm1, %abs_step
  %n_cnt = add i64 %n_div, 1
  br label %finish
n_empty:
  br label %finish

finish:
  %out_s = phi i64 [ %s_pos, %p_calc ], [ %s_pos, %p_empty ], [ %s_neg, %n_calc ], [ %s_neg, %n_empty ]
  %out_c = phi i64 [ %p_cnt, %p_calc ], [ 0, %p_empty ], [ %n_cnt, %n_calc ], [ 0, %n_empty ]
  %r0 = insertvalue { i64, i64 } poison, i64 %out_s, 0
  %r1 = insertvalue { i64, i64 } %r0, i64 %out_c, 1
  ret { i64, i64 } %r1
}


define private fastcc %ArchxStr @archx_str_slice(%ArchxStr %s, i64 %start, i1 %has_start, i64 %stop, i1 %has_stop, i64 %step, ptr %reg) {
entry:
  %sso = alloca [16 x i8], align 8
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %bnds = call fastcc { i64, i64 } @archx_slice_bounds(i64 %len, i64 %start, i1 %has_start, i64 %stop, i1 %has_stop, i64 %step)
  %s_idx = extractvalue { i64, i64 } %bnds, 0
  %cnt = extractvalue { i64, i64 } %bnds, 1
  %empty = icmp sle i64 %cnt, 0
  br i1 %empty, label %ret_empty, label %get_ptr
ret_empty:
  ret %ArchxStr zeroinitializer
get_ptr:
  %is_sso = icmp ule i64 %len, 12
  br i1 %is_sso, label %from_sso, label %from_ptr
from_sso:
  store i64 %w0, ptr %sso, align 8
  %sso8 = getelementptr inbounds i8, ptr %sso, i64 8
  store i64 %w1, ptr %sso8, align 8
  %sso_p = getelementptr inbounds i8, ptr %sso, i64 4
  br label %have_ptr
from_ptr:
  %raw = and i64 %w1, -4
  %heap_p = inttoptr i64 %raw to ptr
  br label %have_ptr
have_ptr:
  %base = phi ptr [ %sso_p, %from_sso ], [ %heap_p, %from_ptr ]
  %unit = icmp eq i64 %step, 1
  br i1 %unit, label %contig, label %strided
contig:
  %sub_p = getelementptr inbounds i8, ptr %base, i64 %s_idx
  %res_c = call fastcc %ArchxStr @archx_str_from_slice(ptr %sub_p, i64 %cnt, ptr %reg)
  ret %ArchxStr %res_c
strided:
  %buf = call noalias ptr @malloc(i64 %cnt)
  %bnull = icmp eq ptr %buf, null
  br i1 %bnull, label %oom, label %sloop_pre
oom:
  call void @archx_oom_fail()
  unreachable
sloop_pre:
  br label %sloop
sloop:
  %i = phi i64 [ 0, %sloop_pre ], [ %inext, %sloop ]
  %cur = phi i64 [ %s_idx, %sloop_pre ], [ %curnext, %sloop ]
  %sp = getelementptr inbounds i8, ptr %base, i64 %cur
  %ch = load i8, ptr %sp, align 1
  %dp = getelementptr inbounds i8, ptr %buf, i64 %i
  store i8 %ch, ptr %dp, align 1
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=runtime detail=slice copy loop index i < cnt <= MAX_STR_LEN (2^31-1); i + 1 fits i64
  %curnext = add i64 %cur, %step
  %more = icmp slt i64 %inext, %cnt
  br i1 %more, label %sloop, label %sdone
sdone:
  %res_s = call fastcc %ArchxStr @archx_str_from_slice(ptr %buf, i64 %cnt, ptr %reg)
  call void @free(ptr %buf)
  ret %ArchxStr %res_s
}

define private fastcc i64 @archx_hash_i64(i64 %k) alwaysinline nounwind {
entry:
  %s1 = lshr i64 %k, 30
  %x1 = xor i64 %k, %s1
  %m1 = mul i64 %x1, -4658895280553007687
  %s2 = lshr i64 %m1, 27
  %x2 = xor i64 %m1, %s2
  %m2 = mul i64 %x2, -7723592293110705685
  %s3 = lshr i64 %m2, 31
  %x3 = xor i64 %m2, %s3
  ret i64 %x3
}

define private fastcc i64 @archx_hash_str(%ArchxStr %s) alwaysinline nounwind {
entry:
  %w0 = extractvalue %ArchxStr %s, 0
  %w1 = extractvalue %ArchxStr %s, 1
  %len = and i64 %w0, 4294967295
  %short = icmp ule i64 %len, 12
  br i1 %short, label %sso_hash, label %long_hash
sso_hash:
  %p0_raw = lshr i64 %w0, 32
  %le4 = icmp ule i64 %len, 4
  br i1 %le4, label %sso_le4, label %sso_gt4
sso_le4:
  %sh0 = shl i64 %len, 3
  %m0_a = shl i64 1, %sh0
  %m0 = sub i64 %m0_a, 1
  %p0_4 = and i64 %p0_raw, %m0
  br label %sso_mix
sso_gt4:
  %eq12 = icmp eq i64 %len, 12
  br i1 %eq12, label %sso_12, label %sso_mid
sso_12:
  br label %sso_mix
sso_mid:
  %rem = sub i64 %len, 4
  %sh1 = shl i64 %rem, 3
  %m1_a = shl i64 1, %sh1
  %m1 = sub i64 %m1_a, 1
  %p1_m = and i64 %w1, %m1
  br label %sso_mix
sso_mix:
  %p0 = phi i64 [ %p0_4, %sso_le4 ], [ %p0_raw, %sso_12 ], [ %p0_raw, %sso_mid ]
  %p1 = phi i64 [ 0, %sso_le4 ], [ %w1, %sso_12 ], [ %p1_m, %sso_mid ]
  %a0 = mul i64 %p0, -7046029254386353131
  %a1 = mul i64 %p1, -4417276706812531889
  %ax = xor i64 %a0, %a1
  %al = xor i64 %ax, %len
  %res_sso = call fastcc i64 @archx_hash_i64(i64 %al)
  ret i64 %res_sso

long_hash:
  %raw = and i64 %w1, -4
  %ptr = inttoptr i64 %raw to ptr
  %seed = mul i64 %len, -7046029254386353131
  br label %l_cond
l_cond:
  %idx = phi i64 [ 0, %long_hash ], [ %idx_next, %l_body ]
  %acc = phi i64 [ %seed, %long_hash ], [ %acc_next, %l_body ]
  %rem_l = sub i64 %len, %idx
  %ge8 = icmp sge i64 %rem_l, 8
  br i1 %ge8, label %l_body, label %l_tail_cond
l_body:
  %lp = getelementptr inbounds i8, ptr %ptr, i64 %idx
  %lane = load i64, ptr %lp, align 1
  %lm = mul i64 %lane, -4417276706812531889
  %lx = xor i64 %acc, %lm
  %lr = call fastcc i64 @archx_hash_i64(i64 %lx)
  %acc_next = add i64 %lr, %idx
  %idx_next = add i64 %idx, 8
  br label %l_cond
l_tail_cond:
  %ti = phi i64 [ %idx, %l_cond ], [ %ti_next, %l_tail_body ]
  %tacc = phi i64 [ %acc, %l_cond ], [ %tacc_next, %l_tail_body ]
  %tmore = icmp slt i64 %ti, %len
  br i1 %tmore, label %l_tail_body, label %l_done
l_tail_body:
  %tp = getelementptr inbounds i8, ptr %ptr, i64 %ti
  %tb = load i8, ptr %tp, align 1
  %tz = zext i8 %tb to i64
  %tx = xor i64 %tacc, %tz
  %tacc_next = mul i64 %tx, 1099511628211
  %ti_next = add i64 %ti, 1
  br label %l_tail_cond
l_done:
  %res_l = call fastcc i64 @archx_hash_i64(i64 %tacc)
  ret i64 %res_l
}

define private fastcc void @archx_dict_set_ctrl(ptr %ctrl, i64 %scap, i64 %slot, i8 %val) alwaysinline nounwind {
entry:
  %p = getelementptr inbounds i8, ptr %ctrl, i64 %slot
  store i8 %val, ptr %p, align 1
  %mir = icmp ult i64 %slot, 16
  br i1 %mir, label %do_mir, label %done
do_mir:
  %moff = add i64 %scap, %slot
  %mp = getelementptr inbounds i8, ptr %ctrl, i64 %moff
  store i8 %val, ptr %mp, align 1
  br label %done
done:
  ret void
}

define private fastcc i64 @archx_dict_new(i64 %meta, ptr %reg) {
entry:
  %is_reg = icmp ne ptr %reg, null
  br i1 %is_reg, label %alloc_reg, label %alloc_heap
alloc_reg:
  %rp = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 64)
  call void @llvm.memset.p0.i64(ptr nonnull align 16 %rp, i8 0, i64 64, i1 false)
  %r_reg_gep = getelementptr inbounds %ArchxDictHdr, ptr %rp, i32 0, i32 3
  store ptr %reg, ptr %r_reg_gep, align 8
  %r_meta_gep = getelementptr inbounds %ArchxDictHdr, ptr %rp, i32 0, i32 7
  store i64 %meta, ptr %r_meta_gep, align 8
  %rpi = ptrtoint ptr %rp to i64
  %rtag = or i64 %rpi, 2
  ret i64 %rtag
alloc_heap:
  %hp = call noalias align 16 ptr @calloc(i64 1, i64 64)
  %hnull = icmp eq ptr %hp, null
  br i1 %hnull, label %oom, label %ok
oom:
  call void @archx_oom_fail()
  unreachable
ok:
  %h_meta_gep = getelementptr inbounds %ArchxDictHdr, ptr %hp, i32 0, i32 7
  store i64 %meta, ptr %h_meta_gep, align 8
  %hpi = ptrtoint ptr %hp to i64
  %htag = or i64 %hpi, 1
  ret i64 %htag
}

define private fastcc i64 @archx_dict_key_hash_at(ptr %keys, i64 %idx, i64 %kind) {
entry:
  %is0 = icmp eq i64 %kind, 0
  br i1 %is0, label %k_i64, label %chk1
k_i64:
  %pi = getelementptr inbounds i64, ptr %keys, i64 %idx
  %vi = load i64, ptr %pi, align 8
  %hi = call fastcc i64 @archx_hash_i64(i64 %vi)
  ret i64 %hi
chk1:
  %is3 = icmp eq i64 %kind, 3
  br i1 %is3, label %k_big, label %chk_rest
chk_rest:
  %is1 = icmp eq i64 %kind, 1
  br i1 %is1, label %k_str, label %k_any
k_any:
  %pa = getelementptr inbounds %ArchxAny, ptr %keys, i64 %idx
  %va = load %ArchxAny, ptr %pa, align 8
  %ha = call fastcc i64 @archx_any_hash(%ArchxAny %va)
  ret i64 %ha
k_str:
  %ps = getelementptr inbounds %ArchxStr, ptr %keys, i64 %idx
  %vs = load %ArchxStr, ptr %ps, align 8
  %hs = call fastcc i64 @archx_hash_str(%ArchxStr %vs)
  ret i64 %hs
k_big:
  %pb = getelementptr inbounds %ArchxBig, ptr %keys, i64 %idx
  %vb = load %ArchxBig, ptr %pb, align 8
  %hb = call fastcc i64 @archx_bigint_hash(%ArchxBig %vb)
  ret i64 %hb
}

define private fastcc void @archx_dict_grow(ptr %hdr) noinline {
entry:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %reg_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 3
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %meta_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 7

  %len = load i64, ptr %len_p, align 8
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
  %old_scap = add i64 %old_mask, 1
  %dbl_scap = shl i64 %old_scap, 1
  %new_scap = select i1 %uninit, i64 16, i64 %dbl_scap
  %new_mask = sub i64 %new_scap, 1
  %sc7 = mul i64 %new_scap, 7
  %new_dcap = lshr i64 %sc7, 3

  %c_mul = mul i64 %new_scap, 5
  %ctrl_bytes = add i64 %c_mul, 16
  %ctrl_init_len = add i64 %new_scap, 16
  %k_bytes = mul i64 %new_dcap, %ksz
  %v_bytes = mul i64 %new_dcap, %vsz
  %has_vals = icmp ugt i64 %vsz, 0
  %in_reg = icmp ne ptr %reg, null
  br i1 %in_reg, label %grow_reg, label %grow_heap
grow_reg:
  %rc = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %ctrl_bytes)
  %rk = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %k_bytes)
  %has_old_k = icmp sgt i64 %len, 0
  br i1 %has_old_k, label %rk_copy, label %rk_done
rk_copy:
  %old_kb = mul i64 %len, %ksz
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %rk, ptr nonnull align 8 %old_keys, i64 %old_kb, i1 false)
  br label %rk_done
rk_done:
  br i1 %has_vals, label %rv_alloc, label %rv_null
rv_alloc:
  %rv = call fastcc nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %v_bytes)
  br i1 %has_old_k, label %rv_copy, label %rv_set
rv_copy:
  %old_vb = mul i64 %len, %vsz
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %rv, ptr nonnull align 1 %old_vals, i64 %old_vb, i1 false)
  br label %rv_set
rv_set:
  br label %alloc_done
rv_null:
  br label %alloc_done
grow_heap:
  %hc = call noalias align 16 ptr @malloc(i64 %ctrl_bytes)
  %hc_null = icmp eq ptr %hc, null
  br i1 %hc_null, label %oom, label %hk_do
hk_do:
  %hk = call ptr @realloc(ptr %old_keys, i64 %k_bytes)
  %hk_null = icmp eq ptr %hk, null
  br i1 %hk_null, label %oom, label %hv_chk
hv_chk:
  br i1 %has_vals, label %hv_do, label %hv_skip
hv_do:
  %hv = call ptr @realloc(ptr %old_vals, i64 %v_bytes)
  %hv_null = icmp eq ptr %hv, null
  br i1 %hv_null, label %oom, label %hfree_old
hv_skip:
  br label %hfree_old
hfree_old:
  %hv_phi = phi ptr [ %hv, %hv_do ], [ null, %hv_skip ]
  call void @free(ptr %old_ctrl)
  br label %alloc_done
oom:
  call void @archx_oom_fail()
  unreachable
alloc_done:
  %new_ctrl = phi ptr [ %rc, %rv_set ], [ %rc, %rv_null ], [ %hc, %hfree_old ]
  %new_keys = phi ptr [ %rk, %rv_set ], [ %rk, %rv_null ], [ %hk, %hfree_old ]
  %new_vals = phi ptr [ %rv, %rv_set ], [ null, %rv_null ], [ %hv_phi, %hfree_old ]
  call void @llvm.memset.p0.i64(ptr nonnull align 1 %new_ctrl, i8 -128, i64 %ctrl_init_len, i1 false)
  %idx_base = getelementptr inbounds i8, ptr %new_ctrl, i64 %ctrl_init_len
  br label %rehash_cond
rehash_cond:
  %i = phi i64 [ 0, %alloc_done ], [ %i_next, %rehash_put ]
  %more = icmp slt i64 %i, %len
  br i1 %more, label %rehash_item, label %rehash_done
rehash_item:
  %h = call fastcc i64 @archx_dict_key_hash_at(ptr %new_keys, i64 %i, i64 %kind)
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %pos0 = and i64 %h, %new_mask
  br label %rprobe
rprobe:
  %pos = phi i64 [ %pos0, %rehash_item ], [ %pos_next, %rprobe_next ]
  %step = phi i64 [ 0, %rehash_item ], [ %step_next, %rprobe_next ]
  %gp = getelementptr inbounds i8, ptr %new_ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %ecmp = icmp eq <16 x i8> %grp, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits = bitcast <16 x i1> %ecmp to i16
  %emask = zext i16 %ebits to i32
  %has_e = icmp ne i32 %emask, 0
  br i1 %has_e, label %rehash_put, label %rprobe_next
rprobe_next:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %new_mask
  br label %rprobe
rehash_put:
  %tz = call i32 @llvm.cttz.i32(i32 %emask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot = and i64 %s_add, %new_mask
  call fastcc void @archx_dict_set_ctrl(ptr %new_ctrl, i64 %new_scap, i64 %slot, i8 %h2)
  %ip = getelementptr inbounds i32, ptr %idx_base, i64 %slot
  %i32v = trunc i64 %i to i32
  store i32 %i32v, ptr %ip, align 4
  %i_next = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%i_next site=runtime detail=dict rehash loop index i < dense length; live container lengths <= MAX_ARRAY_LEN (2^47)
  br label %rehash_cond
rehash_done:
  store i64 %len, ptr %used_p, align 8
  store i64 %new_mask, ptr %mask_p, align 8
  store ptr %new_ctrl, ptr %ctrl_p, align 8
  store ptr %new_keys, ptr %keys_p, align 8
  store ptr %new_vals, ptr %vals_p, align 8
  ret void
}

define private fastcc { i64, i64 } @archx_dict_find_h_i64(i64 %d, i64 %key, i64 %h) alwaysinline {
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %not_found_empty, label %chk_ctrl
chk_ctrl:
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %c_null = icmp eq ptr %ctrl, null
  br i1 %c_null, label %not_found_empty, label %do_probe
do_probe:
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %mask = load i64, ptr %mask_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %h2_ins = insertelement <16 x i8> poison, i8 %h2, i32 0
  %h2_vec = shufflevector <16 x i8> %h2_ins, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0 = and i64 %h, %mask
  br label %probe
probe:
  %pos = phi i64 [ %pos0, %do_probe ], [ %pos_next, %next_grp ]
  %step = phi i64 [ 0, %do_probe ], [ %step_next, %next_grp ]
  %avail = phi i64 [ -1, %do_probe ], [ %avail_cur, %next_grp ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %mcmp = icmp eq <16 x i8> %grp, %h2_vec
  %mbits = bitcast <16 x i1> %mcmp to i16
  %mmask0 = zext i16 %mbits to i32
  br label %mbit
mbit:
  %mmask = phi i32 [ %mmask0, %probe ], [ %mmask_next, %mbit_cont ]
  %has_m = icmp ne i32 %mmask, 0
  br i1 %has_m, label %chk_key, label %chk_empty
chk_key:
  %tz = call i32 @llvm.cttz.i32(i32 %mmask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot = and i64 %s_add, %mask
  %ip = getelementptr inbounds i32, ptr %idx_base, i64 %slot
  %didx32 = load i32, ptr %ip, align 4
  %didx = zext i32 %didx32 to i64
  %kp = getelementptr inbounds i64, ptr %keys, i64 %didx
  %cand_k = load i64, ptr %kp, align 8
  %eq = icmp eq i64 %cand_k, %key
  br i1 %eq, label %found, label %mbit_cont
mbit_cont:
  %mm1 = sub i32 %mmask, 1
  %mmask_next = and i32 %mmask, %mm1
  br label %mbit
chk_empty:
  %need_a = icmp slt i64 %avail, 0
  br i1 %need_a, label %find_a, label %after_a
find_a:
  %acmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits16 = bitcast <16 x i1> %acmp to i16
  %amask0 = zext i16 %abits16 to i32
  %has_a0 = icmp ne i32 %amask0, 0
  br i1 %has_a0, label %set_a, label %after_a
set_a:
  %atz = call i32 @llvm.cttz.i32(i32 %amask0, i1 true)
  %atz64 = zext i32 %atz to i64
  %as_add = add i64 %pos, %atz64
  %aslot = and i64 %as_add, %mask
  br label %after_a
after_a:
  %avail_cur = phi i64 [ %avail, %chk_empty ], [ -1, %find_a ], [ %aslot, %set_a ]
  %ecmp = icmp eq <16 x i8> %grp, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits = bitcast <16 x i1> %ecmp to i16
  %has_e = icmp ne i16 %ebits, 0
  br i1 %has_e, label %not_found_avail, label %next_grp
next_grp:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %probe
found:
  %f0 = insertvalue { i64, i64 } poison, i64 %didx, 0
  %f1 = insertvalue { i64, i64 } %f0, i64 %slot, 1
  ret { i64, i64 } %f1
not_found_avail:
  %nf0 = insertvalue { i64, i64 } poison, i64 -1, 0
  %nf1 = insertvalue { i64, i64 } %nf0, i64 %avail_cur, 1
  ret { i64, i64 } %nf1
not_found_empty:
  ret { i64, i64 } { i64 -1, i64 -1 }
}

define private fastcc { i64, i64 } @archx_dict_find_i64(i64 %d, i64 %key) alwaysinline {
entry:
  %h = call fastcc i64 @archx_hash_i64(i64 %key)
  %res = call fastcc { i64, i64 } @archx_dict_find_h_i64(i64 %d, i64 %key, i64 %h)
  ret { i64, i64 } %res
}

define private fastcc i64 @archx_dict_lookup_i64(i64 %d, i64 %key) alwaysinline {
entry:
  %pair = call fastcc { i64, i64 } @archx_dict_find_i64(i64 %d, i64 %key)
  %didx = extractvalue { i64, i64 } %pair, 0
  ret i64 %didx
}

define private fastcc { i64, i1 } @archx_dict_upsert_i64(i64 %d, i64 %key) {
entry:
  %h = call fastcc i64 @archx_hash_i64(i64 %key)
  %raw = and i64 %d, -4
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %ctrl0 = load ptr, ptr %ctrl_p, align 8
  %uninit = icmp eq ptr %ctrl0, null
  br i1 %uninit, label %do_grow0, label %chk_probe_existing
do_grow0:
  call fastcc void @archx_dict_grow(ptr %hdr)
  br label %probe_insert_init
chk_probe_existing:
  %found_pair = call fastcc { i64, i64 } @archx_dict_find_h_i64(i64 %d, i64 %key, i64 %h)
  %found_idx = extractvalue { i64, i64 } %found_pair, 0
  %avail_slot = extractvalue { i64, i64 } %found_pair, 1
  %exists = icmp sge i64 %found_idx, 0
  br i1 %exists, label %ret_existing, label %chk_cap
ret_existing:
  %re0 = insertvalue { i64, i1 } poison, i64 %found_idx, 0
  %re1 = insertvalue { i64, i1 } %re0, i1 true, 1
  ret { i64, i1 } %re1
chk_cap:
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %used0 = load i64, ptr %used_p, align 8
  %mask0 = load i64, ptr %mask_p, align 8
  %scap0 = add i64 %mask0, 1
  %u1 = add i64 %used0, 1
  %lhs = shl i64 %u1, 3
  %rhs = mul i64 %scap0, 7
  %full = icmp sgt i64 %lhs, %rhs
  br i1 %full, label %do_grow1, label %fast_insert_prep
fast_insert_prep:
  %len_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %keys_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %keys_f = load ptr, ptr %keys_pf, align 8
  %c_init_f = add i64 %scap0, 16
  %idx_base_f = getelementptr inbounds i8, ptr %ctrl0, i64 %c_init_f
  %h2_64_f = lshr i64 %h, 57
  %h2_f = trunc i64 %h2_64_f to i8
  br label %iput_commit
do_grow1:
  call fastcc void @archx_dict_grow(ptr %hdr)
  br label %probe_insert_init
probe_insert_init:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %keys_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %mask = load i64, ptr %mask_p2, align 8
  %keys = load ptr, ptr %keys_p2, align 8
  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %pos0 = and i64 %h, %mask
  br label %iprobe
iprobe:
  %pos = phi i64 [ %pos0, %probe_insert_init ], [ %pos_next, %inext ]
  %step = phi i64 [ 0, %probe_insert_init ], [ %step_next, %inext ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %avail_cmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits = bitcast <16 x i1> %avail_cmp to i16
  %amask = zext i16 %abits to i32
  %has_a = icmp ne i32 %amask, 0
  br i1 %has_a, label %iput, label %inext
inext:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %iprobe
iput:
  %tz = call i32 @llvm.cttz.i32(i32 %amask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot_g = and i64 %s_add, %mask
  br label %iput_commit
iput_commit:
  %slot = phi i64 [ %avail_slot, %fast_insert_prep ], [ %slot_g, %iput ]
  %ctrl_c = phi ptr [ %ctrl0, %fast_insert_prep ], [ %ctrl, %iput ]
  %scap_c = phi i64 [ %scap0, %fast_insert_prep ], [ %scap, %iput ]
  %idx_base_c = phi ptr [ %idx_base_f, %fast_insert_prep ], [ %idx_base, %iput ]
  %keys_c = phi ptr [ %keys_f, %fast_insert_prep ], [ %keys, %iput ]
  %len_pc = phi ptr [ %len_pf, %fast_insert_prep ], [ %len_p, %iput ]
  %used_pc = phi ptr [ %used_pf, %fast_insert_prep ], [ %used_p2, %iput ]
  %h2_c = phi i8 [ %h2_f, %fast_insert_prep ], [ %h2, %iput ]
  %sp_c = getelementptr inbounds i8, ptr %ctrl_c, i64 %slot
  %old_cb = load i8, ptr %sp_c, align 1
  %was_empty = icmp eq i8 %old_cb, -128
  %u_cur = load i64, ptr %used_pc, align 8
  %u_inc = zext i1 %was_empty to i64
  %u_new = add i64 %u_cur, %u_inc
  store i64 %u_new, ptr %used_pc, align 8
  call fastcc void @archx_dict_set_ctrl(ptr %ctrl_c, i64 %scap_c, i64 %slot, i8 %h2_c)
  %d_idx = load i64, ptr %len_pc, align 8
  %d_new = add i64 %d_idx, 1
  store i64 %d_new, ptr %len_pc, align 8
  %ip = getelementptr inbounds i32, ptr %idx_base_c, i64 %slot
  %d_idx32 = trunc i64 %d_idx to i32
  store i32 %d_idx32, ptr %ip, align 4
  %stored_k = add i64 %key, 0
  %kp = getelementptr inbounds i64, ptr %keys_c, i64 %d_idx
  store i64 %stored_k, ptr %kp, align 8
  %rn0 = insertvalue { i64, i1 } poison, i64 %d_idx, 0
  %rn1 = insertvalue { i64, i1 } %rn0, i1 false, 1
  ret { i64, i1 } %rn1
}

define private fastcc { i64, i64 } @archx_dict_find_h_str(i64 %d, %ArchxStr %key, i64 %h) alwaysinline {
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %not_found_empty, label %chk_ctrl
chk_ctrl:
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %c_null = icmp eq ptr %ctrl, null
  br i1 %c_null, label %not_found_empty, label %do_probe
do_probe:
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %mask = load i64, ptr %mask_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %h2_ins = insertelement <16 x i8> poison, i8 %h2, i32 0
  %h2_vec = shufflevector <16 x i8> %h2_ins, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0 = and i64 %h, %mask
  br label %probe
probe:
  %pos = phi i64 [ %pos0, %do_probe ], [ %pos_next, %next_grp ]
  %step = phi i64 [ 0, %do_probe ], [ %step_next, %next_grp ]
  %avail = phi i64 [ -1, %do_probe ], [ %avail_cur, %next_grp ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %mcmp = icmp eq <16 x i8> %grp, %h2_vec
  %mbits = bitcast <16 x i1> %mcmp to i16
  %mmask0 = zext i16 %mbits to i32
  br label %mbit
mbit:
  %mmask = phi i32 [ %mmask0, %probe ], [ %mmask_next, %mbit_cont ]
  %has_m = icmp ne i32 %mmask, 0
  br i1 %has_m, label %chk_key, label %chk_empty
chk_key:
  %tz = call i32 @llvm.cttz.i32(i32 %mmask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot = and i64 %s_add, %mask
  %ip = getelementptr inbounds i32, ptr %idx_base, i64 %slot
  %didx32 = load i32, ptr %ip, align 4
  %didx = zext i32 %didx32 to i64
  %kp = getelementptr inbounds %ArchxStr, ptr %keys, i64 %didx
  %cand_k = load %ArchxStr, ptr %kp, align 8
  %eq = call fastcc i1 @archx_str_eq(%ArchxStr %cand_k, %ArchxStr %key)
  br i1 %eq, label %found, label %mbit_cont
mbit_cont:
  %mm1 = sub i32 %mmask, 1
  %mmask_next = and i32 %mmask, %mm1
  br label %mbit
chk_empty:
  %need_a = icmp slt i64 %avail, 0
  br i1 %need_a, label %find_a, label %after_a
find_a:
  %acmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits16 = bitcast <16 x i1> %acmp to i16
  %amask0 = zext i16 %abits16 to i32
  %has_a0 = icmp ne i32 %amask0, 0
  br i1 %has_a0, label %set_a, label %after_a
set_a:
  %atz = call i32 @llvm.cttz.i32(i32 %amask0, i1 true)
  %atz64 = zext i32 %atz to i64
  %as_add = add i64 %pos, %atz64
  %aslot = and i64 %as_add, %mask
  br label %after_a
after_a:
  %avail_cur = phi i64 [ %avail, %chk_empty ], [ -1, %find_a ], [ %aslot, %set_a ]
  %ecmp = icmp eq <16 x i8> %grp, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits = bitcast <16 x i1> %ecmp to i16
  %has_e = icmp ne i16 %ebits, 0
  br i1 %has_e, label %not_found_avail, label %next_grp
next_grp:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %probe
found:
  %f0 = insertvalue { i64, i64 } poison, i64 %didx, 0
  %f1 = insertvalue { i64, i64 } %f0, i64 %slot, 1
  ret { i64, i64 } %f1
not_found_avail:
  %nf0 = insertvalue { i64, i64 } poison, i64 -1, 0
  %nf1 = insertvalue { i64, i64 } %nf0, i64 %avail_cur, 1
  ret { i64, i64 } %nf1
not_found_empty:
  ret { i64, i64 } { i64 -1, i64 -1 }
}

define private fastcc { i64, i64 } @archx_dict_find_str(i64 %d, %ArchxStr %key) alwaysinline {
entry:
  %h = call fastcc i64 @archx_hash_str(%ArchxStr %key)
  %res = call fastcc { i64, i64 } @archx_dict_find_h_str(i64 %d, %ArchxStr %key, i64 %h)
  ret { i64, i64 } %res
}

define private fastcc i64 @archx_dict_lookup_str(i64 %d, %ArchxStr %key) alwaysinline {
entry:
  %pair = call fastcc { i64, i64 } @archx_dict_find_str(i64 %d, %ArchxStr %key)
  %didx = extractvalue { i64, i64 } %pair, 0
  ret i64 %didx
}

define private fastcc { i64, i1 } @archx_dict_upsert_str(i64 %d, %ArchxStr %key) {
entry:
  %h = call fastcc i64 @archx_hash_str(%ArchxStr %key)
  %raw = and i64 %d, -4
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %ctrl0 = load ptr, ptr %ctrl_p, align 8
  %uninit = icmp eq ptr %ctrl0, null
  br i1 %uninit, label %do_grow0, label %chk_probe_existing
do_grow0:
  call fastcc void @archx_dict_grow(ptr %hdr)
  br label %probe_insert_init
chk_probe_existing:
  %found_pair = call fastcc { i64, i64 } @archx_dict_find_h_str(i64 %d, %ArchxStr %key, i64 %h)
  %found_idx = extractvalue { i64, i64 } %found_pair, 0
  %avail_slot = extractvalue { i64, i64 } %found_pair, 1
  %exists = icmp sge i64 %found_idx, 0
  br i1 %exists, label %ret_existing, label %chk_cap
ret_existing:
  %re0 = insertvalue { i64, i1 } poison, i64 %found_idx, 0
  %re1 = insertvalue { i64, i1 } %re0, i1 true, 1
  ret { i64, i1 } %re1
chk_cap:
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %used0 = load i64, ptr %used_p, align 8
  %mask0 = load i64, ptr %mask_p, align 8
  %scap0 = add i64 %mask0, 1
  %u1 = add i64 %used0, 1
  %lhs = shl i64 %u1, 3
  %rhs = mul i64 %scap0, 7
  %full = icmp sgt i64 %lhs, %rhs
  br i1 %full, label %do_grow1, label %fast_insert_prep
fast_insert_prep:
  %len_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %keys_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %keys_f = load ptr, ptr %keys_pf, align 8
  %c_init_f = add i64 %scap0, 16
  %idx_base_f = getelementptr inbounds i8, ptr %ctrl0, i64 %c_init_f
  %h2_64_f = lshr i64 %h, 57
  %h2_f = trunc i64 %h2_64_f to i8
  br label %iput_commit
do_grow1:
  call fastcc void @archx_dict_grow(ptr %hdr)
  br label %probe_insert_init
probe_insert_init:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %keys_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %mask = load i64, ptr %mask_p2, align 8
  %keys = load ptr, ptr %keys_p2, align 8
  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %pos0 = and i64 %h, %mask
  br label %iprobe
iprobe:
  %pos = phi i64 [ %pos0, %probe_insert_init ], [ %pos_next, %inext ]
  %step = phi i64 [ 0, %probe_insert_init ], [ %step_next, %inext ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %avail_cmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits = bitcast <16 x i1> %avail_cmp to i16
  %amask = zext i16 %abits to i32
  %has_a = icmp ne i32 %amask, 0
  br i1 %has_a, label %iput, label %inext
inext:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %iprobe
iput:
  %tz = call i32 @llvm.cttz.i32(i32 %amask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot_g = and i64 %s_add, %mask
  br label %iput_commit
iput_commit:
  %slot = phi i64 [ %avail_slot, %fast_insert_prep ], [ %slot_g, %iput ]
  %ctrl_c = phi ptr [ %ctrl0, %fast_insert_prep ], [ %ctrl, %iput ]
  %scap_c = phi i64 [ %scap0, %fast_insert_prep ], [ %scap, %iput ]
  %idx_base_c = phi ptr [ %idx_base_f, %fast_insert_prep ], [ %idx_base, %iput ]
  %keys_c = phi ptr [ %keys_f, %fast_insert_prep ], [ %keys, %iput ]
  %len_pc = phi ptr [ %len_pf, %fast_insert_prep ], [ %len_p, %iput ]
  %used_pc = phi ptr [ %used_pf, %fast_insert_prep ], [ %used_p2, %iput ]
  %h2_c = phi i8 [ %h2_f, %fast_insert_prep ], [ %h2, %iput ]
  %sp_c = getelementptr inbounds i8, ptr %ctrl_c, i64 %slot
  %old_cb = load i8, ptr %sp_c, align 1
  %was_empty = icmp eq i8 %old_cb, -128
  %u_cur = load i64, ptr %used_pc, align 8
  %u_inc = zext i1 %was_empty to i64
  %u_new = add i64 %u_cur, %u_inc
  store i64 %u_new, ptr %used_pc, align 8
  call fastcc void @archx_dict_set_ctrl(ptr %ctrl_c, i64 %scap_c, i64 %slot, i8 %h2_c)
  %d_idx = load i64, ptr %len_pc, align 8
  %d_new = add i64 %d_idx, 1
  store i64 %d_new, ptr %len_pc, align 8
  %ip = getelementptr inbounds i32, ptr %idx_base_c, i64 %slot
  %d_idx32 = trunc i64 %d_idx to i32
  store i32 %d_idx32, ptr %ip, align 4
  %stored_k = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %key)
  %kp = getelementptr inbounds %ArchxStr, ptr %keys_c, i64 %d_idx
  store %ArchxStr %stored_k, ptr %kp, align 8
  %rn0 = insertvalue { i64, i1 } poison, i64 %d_idx, 0
  %rn1 = insertvalue { i64, i1 } %rn0, i1 false, 1
  ret { i64, i1 } %rn1
}

define private fastcc { i64, i64 } @archx_dict_find_h_any(i64 %d, %ArchxAny %key, i64 %h) {
entry:
  %raw = and i64 %d, -4
  %is_z = icmp eq i64 %raw, 0
  br i1 %is_z, label %not_found_empty, label %chk_ctrl
chk_ctrl:
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %c_null = icmp eq ptr %ctrl, null
  br i1 %c_null, label %not_found_empty, label %do_probe
do_probe:
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %mask = load i64, ptr %mask_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %h2_ins = insertelement <16 x i8> poison, i8 %h2, i32 0
  %h2_vec = shufflevector <16 x i8> %h2_ins, <16 x i8> poison, <16 x i32> zeroinitializer
  %pos0 = and i64 %h, %mask
  br label %probe
probe:
  %pos = phi i64 [ %pos0, %do_probe ], [ %pos_next, %next_grp ]
  %step = phi i64 [ 0, %do_probe ], [ %step_next, %next_grp ]
  %avail = phi i64 [ -1, %do_probe ], [ %avail_cur, %next_grp ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %mcmp = icmp eq <16 x i8> %grp, %h2_vec
  %mbits = bitcast <16 x i1> %mcmp to i16
  %mmask0 = zext i16 %mbits to i32
  br label %mbit
mbit:
  %mmask = phi i32 [ %mmask0, %probe ], [ %mmask_next, %mbit_cont ]
  %has_m = icmp ne i32 %mmask, 0
  br i1 %has_m, label %chk_key, label %chk_empty
chk_key:
  %tz = call i32 @llvm.cttz.i32(i32 %mmask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot = and i64 %s_add, %mask
  %ip = getelementptr inbounds i32, ptr %idx_base, i64 %slot
  %didx32 = load i32, ptr %ip, align 4
  %didx = zext i32 %didx32 to i64
  %kp = getelementptr inbounds %ArchxAny, ptr %keys, i64 %didx
  %cand_k = load %ArchxAny, ptr %kp, align 8
  %eq = call fastcc i1 @archx_any_eq(%ArchxAny %cand_k, %ArchxAny %key)
  br i1 %eq, label %found, label %mbit_cont
mbit_cont:
  %mm1 = sub i32 %mmask, 1
  %mmask_next = and i32 %mmask, %mm1
  br label %mbit
chk_empty:
  %need_a = icmp slt i64 %avail, 0
  br i1 %need_a, label %find_a, label %after_a
find_a:
  %acmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits16 = bitcast <16 x i1> %acmp to i16
  %amask0 = zext i16 %abits16 to i32
  %has_a0 = icmp ne i32 %amask0, 0
  br i1 %has_a0, label %set_a, label %after_a
set_a:
  %atz = call i32 @llvm.cttz.i32(i32 %amask0, i1 true)
  %atz64 = zext i32 %atz to i64
  %as_add = add i64 %pos, %atz64
  %aslot = and i64 %as_add, %mask
  br label %after_a
after_a:
  %avail_cur = phi i64 [ %avail, %chk_empty ], [ -1, %find_a ], [ %aslot, %set_a ]
  %ecmp = icmp eq <16 x i8> %grp, <i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128, i8 -128>
  %ebits = bitcast <16 x i1> %ecmp to i16
  %has_e = icmp ne i16 %ebits, 0
  br i1 %has_e, label %not_found_avail, label %next_grp
next_grp:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %probe
found:
  %f0 = insertvalue { i64, i64 } poison, i64 %didx, 0
  %f1 = insertvalue { i64, i64 } %f0, i64 %slot, 1
  ret { i64, i64 } %f1
not_found_avail:
  %nf0 = insertvalue { i64, i64 } poison, i64 -1, 0
  %nf1 = insertvalue { i64, i64 } %nf0, i64 %avail_cur, 1
  ret { i64, i64 } %nf1
not_found_empty:
  ret { i64, i64 } { i64 -1, i64 -1 }
}

define private fastcc { i64, i64 } @archx_dict_find_any(i64 %d, %ArchxAny %key) {
entry:
  %h = call fastcc i64 @archx_any_hash(%ArchxAny %key)
  %res = call fastcc { i64, i64 } @archx_dict_find_h_any(i64 %d, %ArchxAny %key, i64 %h)
  ret { i64, i64 } %res
}

define private fastcc i64 @archx_dict_lookup_any(i64 %d, %ArchxAny %key) {
entry:
  %pair = call fastcc { i64, i64 } @archx_dict_find_any(i64 %d, %ArchxAny %key)
  %didx = extractvalue { i64, i64 } %pair, 0
  ret i64 %didx
}

define private fastcc { i64, i1 } @archx_dict_upsert_any(i64 %d, %ArchxAny %key) {
entry:
  %h = call fastcc i64 @archx_any_hash(%ArchxAny %key)
  %raw = and i64 %d, -4
  %hdr = inttoptr i64 %raw to ptr
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %ctrl0 = load ptr, ptr %ctrl_p, align 8
  %uninit = icmp eq ptr %ctrl0, null
  br i1 %uninit, label %do_grow0, label %chk_probe_existing
do_grow0:
  call fastcc void @archx_dict_grow(ptr %hdr)
  br label %probe_insert_init
chk_probe_existing:
  %found_pair = call fastcc { i64, i64 } @archx_dict_find_h_any(i64 %d, %ArchxAny %key, i64 %h)
  %found_idx = extractvalue { i64, i64 } %found_pair, 0
  %avail_slot = extractvalue { i64, i64 } %found_pair, 1
  %exists = icmp sge i64 %found_idx, 0
  br i1 %exists, label %ret_existing, label %chk_cap
ret_existing:
  %re0 = insertvalue { i64, i1 } poison, i64 %found_idx, 0
  %re1 = insertvalue { i64, i1 } %re0, i1 true, 1
  ret { i64, i1 } %re1
chk_cap:
  %used_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %used0 = load i64, ptr %used_p, align 8
  %mask0 = load i64, ptr %mask_p, align 8
  %scap0 = add i64 %mask0, 1
  %u1 = add i64 %used0, 1
  %lhs = shl i64 %u1, 3
  %rhs = mul i64 %scap0, 7
  %full = icmp sgt i64 %lhs, %rhs
  br i1 %full, label %do_grow1, label %fast_insert_prep
fast_insert_prep:
  %len_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %keys_pf = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %keys_f = load ptr, ptr %keys_pf, align 8
  %c_init_f = add i64 %scap0, 16
  %idx_base_f = getelementptr inbounds i8, ptr %ctrl0, i64 %c_init_f
  %h2_64_f = lshr i64 %h, 57
  %h2_f = trunc i64 %h2_64_f to i8
  br label %iput_commit
do_grow1:
  call fastcc void @archx_dict_grow(ptr %hdr)
  br label %probe_insert_init
probe_insert_init:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %used_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 1
  %mask_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %keys_p2 = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %mask = load i64, ptr %mask_p2, align 8
  %keys = load ptr, ptr %keys_p2, align 8
  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %pos0 = and i64 %h, %mask
  br label %iprobe
iprobe:
  %pos = phi i64 [ %pos0, %probe_insert_init ], [ %pos_next, %inext ]
  %step = phi i64 [ 0, %probe_insert_init ], [ %step_next, %inext ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %avail_cmp = icmp slt <16 x i8> %grp, zeroinitializer
  %abits = bitcast <16 x i1> %avail_cmp to i16
  %amask = zext i16 %abits to i32
  %has_a = icmp ne i32 %amask, 0
  br i1 %has_a, label %iput, label %inext
inext:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %iprobe
iput:
  %tz = call i32 @llvm.cttz.i32(i32 %amask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %slot_g = and i64 %s_add, %mask
  br label %iput_commit
iput_commit:
  %slot = phi i64 [ %avail_slot, %fast_insert_prep ], [ %slot_g, %iput ]
  %ctrl_c = phi ptr [ %ctrl0, %fast_insert_prep ], [ %ctrl, %iput ]
  %scap_c = phi i64 [ %scap0, %fast_insert_prep ], [ %scap, %iput ]
  %idx_base_c = phi ptr [ %idx_base_f, %fast_insert_prep ], [ %idx_base, %iput ]
  %keys_c = phi ptr [ %keys_f, %fast_insert_prep ], [ %keys, %iput ]
  %len_pc = phi ptr [ %len_pf, %fast_insert_prep ], [ %len_p, %iput ]
  %used_pc = phi ptr [ %used_pf, %fast_insert_prep ], [ %used_p2, %iput ]
  %h2_c = phi i8 [ %h2_f, %fast_insert_prep ], [ %h2, %iput ]
  %sp_c = getelementptr inbounds i8, ptr %ctrl_c, i64 %slot
  %old_cb = load i8, ptr %sp_c, align 1
  %was_empty = icmp eq i8 %old_cb, -128
  %u_cur = load i64, ptr %used_pc, align 8
  %u_inc = zext i1 %was_empty to i64
  %u_new = add i64 %u_cur, %u_inc
  store i64 %u_new, ptr %used_pc, align 8
  call fastcc void @archx_dict_set_ctrl(ptr %ctrl_c, i64 %scap_c, i64 %slot, i8 %h2_c)
  %d_idx = load i64, ptr %len_pc, align 8
  %d_new = add i64 %d_idx, 1
  store i64 %d_new, ptr %len_pc, align 8
  %ip = getelementptr inbounds i32, ptr %idx_base_c, i64 %slot
  %d_idx32 = trunc i64 %d_idx to i32
  store i32 %d_idx32, ptr %ip, align 4
  %stored_k = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %key)
  %kp = getelementptr inbounds %ArchxAny, ptr %keys_c, i64 %d_idx
  store %ArchxAny %stored_k, ptr %kp, align 8
  %rn0 = insertvalue { i64, i1 } poison, i64 %d_idx, 0
  %rn1 = insertvalue { i64, i1 } %rn0, i1 false, 1
  ret { i64, i1 } %rn1
}

define private fastcc void @archx_dict_erase_slot(ptr %hdr, i64 %sparse_slot) {
entry:
  %len_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 0
  %mask_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 2
  %ctrl_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 4
  %keys_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 5
  %vals_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 6
  %meta_p = getelementptr inbounds %ArchxDictHdr, ptr %hdr, i32 0, i32 7

  %len = load i64, ptr %len_p, align 8
  %mask = load i64, ptr %mask_p, align 8
  %ctrl = load ptr, ptr %ctrl_p, align 8
  %keys = load ptr, ptr %keys_p, align 8
  %vals = load ptr, ptr %vals_p, align 8
  %meta = load i64, ptr %meta_p, align 8

  %scap = add i64 %mask, 1
  %c_init = add i64 %scap, 16
  %idx_base = getelementptr inbounds i8, ptr %ctrl, i64 %c_init
  %sp_ip = getelementptr inbounds i32, ptr %idx_base, i64 %sparse_slot
  %d_idx32 = load i32, ptr %sp_ip, align 4
  %d_idx = zext i32 %d_idx32 to i64

  call fastcc void @archx_dict_set_ctrl(ptr %ctrl, i64 %scap, i64 %sparse_slot, i8 -2)
  %last = sub i64 %len, 1
  store i64 %last, ptr %len_p, align 8
  %need_swap = icmp slt i64 %d_idx, %last
  br i1 %need_swap, label %do_swap, label %done
do_swap:
  %kind = and i64 %meta, 255
  %ksz_sh = lshr i64 %meta, 8
  %ksz = and i64 %ksz_sh, 16777215
  %vsz = lshr i64 %meta, 32

  %kd_off = mul i64 %d_idx, %ksz
  %kl_off = mul i64 %last, %ksz
  %kd_p = getelementptr inbounds i8, ptr %keys, i64 %kd_off
  %kl_p = getelementptr inbounds i8, ptr %keys, i64 %kl_off
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %kd_p, ptr nonnull align 1 %kl_p, i64 %ksz, i1 false)

  %has_v = icmp ugt i64 %vsz, 0
  br i1 %has_v, label %swap_v, label %fix_sparse
swap_v:
  %vd_off = mul i64 %d_idx, %vsz
  %vl_off = mul i64 %last, %vsz
  %vd_p = getelementptr inbounds i8, ptr %vals, i64 %vd_off
  %vl_p = getelementptr inbounds i8, ptr %vals, i64 %vl_off
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %vd_p, ptr nonnull align 1 %vl_p, i64 %vsz, i1 false)
  br label %fix_sparse
fix_sparse:
  %h = call fastcc i64 @archx_dict_key_hash_at(ptr %keys, i64 %d_idx, i64 %kind)
  %h2_64 = lshr i64 %h, 57
  %h2 = trunc i64 %h2_64 to i8
  %h2_ins = insertelement <16 x i8> poison, i8 %h2, i32 0
  %h2_vec = shufflevector <16 x i8> %h2_ins, <16 x i8> poison, <16 x i32> zeroinitializer
  %last32 = trunc i64 %last to i32
  %pos0 = and i64 %h, %mask
  br label %fprobe
fprobe:
  %pos = phi i64 [ %pos0, %fix_sparse ], [ %pos_next, %fnext_grp ]
  %step = phi i64 [ 0, %fix_sparse ], [ %step_next, %fnext_grp ]
  %gp = getelementptr inbounds i8, ptr %ctrl, i64 %pos
  %grp = load <16 x i8>, ptr %gp, align 1
  %mcmp = icmp eq <16 x i8> %grp, %h2_vec
  %mbits = bitcast <16 x i1> %mcmp to i16
  %mmask0 = zext i16 %mbits to i32
  br label %fbit
fbit:
  %mmask = phi i32 [ %mmask0, %fprobe ], [ %mmask_next, %fbit_cont ]
  %has_m = icmp ne i32 %mmask, 0
  br i1 %has_m, label %fchk, label %fnext_grp
fchk:
  %tz = call i32 @llvm.cttz.i32(i32 %mmask, i1 true)
  %tz64 = zext i32 %tz to i64
  %s_add = add i64 %pos, %tz64
  %cand = and i64 %s_add, %mask
  %cip = getelementptr inbounds i32, ptr %idx_base, i64 %cand
  %cv = load i32, ptr %cip, align 4
  %hit = icmp eq i32 %cv, %last32
  br i1 %hit, label %fupdate, label %fbit_cont
fbit_cont:
  %mm1 = sub i32 %mmask, 1
  %mmask_next = and i32 %mmask, %mm1
  br label %fbit
fnext_grp:
  %step_next = add i64 %step, 16
  %padd = add i64 %pos, %step_next
  %pos_next = and i64 %padd, %mask
  br label %fprobe
fupdate:
  store i32 %d_idx32, ptr %cip, align 4
  br label %done
done:
  ret void
}
@.any.msg.divzero = private unnamed_addr constant [17 x i8] c"division by zero\00", align 1
@.any.msg.negshift = private unnamed_addr constant [21 x i8] c"negative shift count\00", align 1
@.any.msg.zeronegpow = private unnamed_addr constant [25 x i8] c"zero to a negative power\00", align 1
@.any.msg.overflow = private unnamed_addr constant [17 x i8] c"integer overflow\00", align 1
@.any.msg.listindex = private unnamed_addr constant [24 x i8] c"list index out of range\00", align 1
@.any.msg.strindex = private unnamed_addr constant [26 x i8] c"string index out of range\00", align 1
@.any.msg.strfmt = private unnamed_addr constant [53 x i8] c"not all arguments converted during string formatting\00", align 1
@.any.msg.bigbitwise = private unnamed_addr constant [50 x i8] c"bitwise operations on huge ints are not supported\00", align 1
@.any.msg.missingkey = private unnamed_addr constant [14 x i8] c"key not found\00", align 1
@.any.msg.negexp = private unnamed_addr constant [61 x i8] c"negative exponent in integer `**` (convert to `float` first)\00", align 1
@.any.msg.0.0 = private unnamed_addr constant [37 x i8] c"unsupported operand type(s) for +: '\00", align 1
@.any.msg.0.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.0.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.1.0 = private unnamed_addr constant [37 x i8] c"unsupported operand type(s) for -: '\00", align 1
@.any.msg.1.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.1.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.2.0 = private unnamed_addr constant [37 x i8] c"unsupported operand type(s) for *: '\00", align 1
@.any.msg.2.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.2.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.3.0 = private unnamed_addr constant [37 x i8] c"unsupported operand type(s) for /: '\00", align 1
@.any.msg.3.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.3.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.4.0 = private unnamed_addr constant [38 x i8] c"unsupported operand type(s) for //: '\00", align 1
@.any.msg.4.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.4.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.5.0 = private unnamed_addr constant [37 x i8] c"unsupported operand type(s) for %: '\00", align 1
@.any.msg.5.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.5.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.6.0 = private unnamed_addr constant [47 x i8] c"unsupported operand type(s) for ** or pow(): '\00", align 1
@.any.msg.6.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.6.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.7.0 = private unnamed_addr constant [37 x i8] c"unsupported operand type(s) for &: '\00", align 1
@.any.msg.7.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.7.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.8.0 = private unnamed_addr constant [37 x i8] c"unsupported operand type(s) for |: '\00", align 1
@.any.msg.8.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.8.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.9.0 = private unnamed_addr constant [37 x i8] c"unsupported operand type(s) for ^: '\00", align 1
@.any.msg.9.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.9.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.10.0 = private unnamed_addr constant [38 x i8] c"unsupported operand type(s) for <<: '\00", align 1
@.any.msg.10.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.10.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.11.0 = private unnamed_addr constant [38 x i8] c"unsupported operand type(s) for >>: '\00", align 1
@.any.msg.11.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.11.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.20.0 = private unnamed_addr constant [32 x i8] c"can only concatenate str (not \22\00", align 1
@.any.msg.20.2 = private unnamed_addr constant [10 x i8] c"\22) to str\00", align 1
@.any.msg.21.0 = private unnamed_addr constant [33 x i8] c"can only concatenate list (not \22\00", align 1
@.any.msg.21.2 = private unnamed_addr constant [11 x i8] c"\22) to list\00", align 1
@.any.msg.22.0 = private unnamed_addr constant [45 x i8] c"can't multiply sequence by non-int of type '\00", align 1
@.any.msg.22.2 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.23.0 = private unnamed_addr constant [45 x i8] c"can't multiply sequence by non-int of type '\00", align 1
@.any.msg.23.2 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.24.0 = private unnamed_addr constant [41 x i8] c"'<' not supported between instances of '\00", align 1
@.any.msg.24.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.24.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.25.0 = private unnamed_addr constant [41 x i8] c"'>' not supported between instances of '\00", align 1
@.any.msg.25.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.25.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.26.0 = private unnamed_addr constant [42 x i8] c"'<=' not supported between instances of '\00", align 1
@.any.msg.26.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.26.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.27.0 = private unnamed_addr constant [42 x i8] c"'>=' not supported between instances of '\00", align 1
@.any.msg.27.2 = private unnamed_addr constant [8 x i8] c"' and '\00", align 1
@.any.msg.27.4 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.28.0 = private unnamed_addr constant [32 x i8] c"bad operand type for unary -: '\00", align 1
@.any.msg.28.2 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.29.0 = private unnamed_addr constant [32 x i8] c"bad operand type for unary ~: '\00", align 1
@.any.msg.29.2 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.30.0 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.30.2 = private unnamed_addr constant [30 x i8] c"' object is not subscriptable\00", align 1
@.any.msg.31.0 = private unnamed_addr constant [46 x i8] c"list indices must be integers or slices, not \00", align 1
@.any.msg.32.0 = private unnamed_addr constant [39 x i8] c"string indices must be integers, not '\00", align 1
@.any.msg.32.2 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.33.0 = private unnamed_addr constant [17 x i8] c"object of type '\00", align 1
@.any.msg.33.2 = private unnamed_addr constant [15 x i8] c"' has no len()\00", align 1
@.any.msg.34.0 = private unnamed_addr constant [19 x i8] c"argument of type '\00", align 1
@.any.msg.34.2 = private unnamed_addr constant [33 x i8] c"' is not a container or iterable\00", align 1
@.any.msg.35.0 = private unnamed_addr constant [52 x i8] c"'in <string>' requires string as left operand, not \00", align 1
@.any.msg.36.0 = private unnamed_addr constant [19 x i8] c"unhashable type: '\00", align 1
@.any.msg.36.2 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.37.0 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.37.2 = private unnamed_addr constant [25 x i8] c"' object is not callable\00", align 1
@.any.msg.38.0 = private unnamed_addr constant [2 x i8] c"'\00", align 1
@.any.msg.38.2 = private unnamed_addr constant [42 x i8] c"' object does not support item assignment\00", align 1
@.any.trap.fmt = private unnamed_addr constant [45 x i8] c"archx runtime panic: %s:%lld:%lld: %s: %.*s\0A\00", align 1
@.any.srcfile = private unnamed_addr constant [31 x i8] c"collections_dynamic.archx.lang\00", align 1
@.any.kind.type = private unnamed_addr constant [10 x i8] c"TypeError\00", align 1
@.any.kind.zerodiv = private unnamed_addr constant [18 x i8] c"ZeroDivisionError\00", align 1
@.any.kind.overflow = private unnamed_addr constant [14 x i8] c"OverflowError\00", align 1
@.any.kind.index = private unnamed_addr constant [11 x i8] c"IndexError\00", align 1
@.any.kind.key = private unnamed_addr constant [9 x i8] c"KeyError\00", align 1
@.any.kind.value = private unnamed_addr constant [11 x i8] c"ValueError\00", align 1
@.any.kind.other = private unnamed_addr constant [10 x i8] c"Exception\00", align 1

define private fastcc ptr @archx_any_kind_name(i64 %kind) nounwind {
entry:
  switch i64 %kind, label %other [
    i64 10, label %ty
    i64 3, label %zd
    i64 4, label %ov
    i64 7, label %ix
    i64 8, label %ky
    i64 9, label %va
  ]
ty:
  ret ptr @.any.kind.type
zd:
  ret ptr @.any.kind.zerodiv
ov:
  ret ptr @.any.kind.overflow
ix:
  ret ptr @.any.kind.index
ky:
  ret ptr @.any.kind.key
va:
  ret ptr @.any.kind.value
other:
  ret ptr @.any.kind.other
}

define private fastcc void @archx_any_fail(i64 %kind, %ArchxStr %msg) {
entry:
  %loc = load i64, ptr @__archx_any_loc, align 8
  %line = lshr i64 %loc, 32
  %col = and i64 %loc, 4294967295
  %name = call fastcc ptr @archx_any_kind_name(i64 %kind)
  %tmp = alloca [12 x i8], align 4
  %w0 = extractvalue %ArchxStr %msg, 0
  %w1 = extractvalue %ArchxStr %msg, 1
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
  %len32 = trunc i64 %len to i32
  %r = call i32 (ptr, ...) @printf(ptr @.any.trap.fmt, ptr @.any.srcfile, i64 %line, i64 %col, ptr %name, i32 %len32, ptr nonnull %data)
  call void @exit(i32 101)
  unreachable
}

define private fastcc void @archx_any_fail_static(i64 %kind, ptr %msg, i64 %len) {
entry:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %msg, i64 %len, ptr null)
  call fastcc void @archx_any_fail(i64 %kind, %ArchxStr %s)
  ret void
}
@.any.msg.default = private unnamed_addr constant [19 x i8] c"dynamic type error\00", align 1
define private fastcc %ArchxStr @archx_any_error_msg(i64 %pattern, %ArchxAny %a, %ArchxAny %b) {
entry:
  switch i64 %pattern, label %default [
    i64 0, label %pat0
    i64 1, label %pat1
    i64 2, label %pat2
    i64 3, label %pat3
    i64 4, label %pat4
    i64 5, label %pat5
    i64 6, label %pat6
    i64 7, label %pat7
    i64 8, label %pat8
    i64 9, label %pat9
    i64 10, label %pat10
    i64 11, label %pat11
    i64 20, label %pat20
    i64 21, label %pat21
    i64 22, label %pat22
    i64 23, label %pat23
    i64 24, label %pat24
    i64 25, label %pat25
    i64 26, label %pat26
    i64 27, label %pat27
    i64 28, label %pat28
    i64 29, label %pat29
    i64 30, label %pat30
    i64 31, label %pat31
    i64 32, label %pat32
    i64 33, label %pat33
    i64 34, label %pat34
    i64 35, label %pat35
    i64 36, label %pat36
    i64 37, label %pat37
    i64 38, label %pat38
  ]
default:
  %dflt = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.default, i64 17, ptr null)
  ret %ArchxStr %dflt
pat0:
  %p0_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.0.0, i64 36, ptr null)
  %p0_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p0_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p0_0lit, %ArchxStr %p0_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p0_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p0_ta)
  %p0_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.0.2, i64 7, ptr null)
  %p0_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p0_c1, %ArchxStr %p0_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p0_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p0_2lit)
  %p0_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p0_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p0_c2, %ArchxStr %p0_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p0_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p0_tb)
  %p0_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.0.4, i64 1, ptr null)
  %p0_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p0_c3, %ArchxStr %p0_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p0_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p0_4lit)
  ret %ArchxStr %p0_c4
pat1:
  %p1_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.1.0, i64 36, ptr null)
  %p1_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p1_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p1_0lit, %ArchxStr %p1_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p1_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p1_ta)
  %p1_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.1.2, i64 7, ptr null)
  %p1_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p1_c1, %ArchxStr %p1_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p1_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p1_2lit)
  %p1_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p1_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p1_c2, %ArchxStr %p1_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p1_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p1_tb)
  %p1_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.1.4, i64 1, ptr null)
  %p1_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p1_c3, %ArchxStr %p1_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p1_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p1_4lit)
  ret %ArchxStr %p1_c4
pat2:
  %p2_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.2.0, i64 36, ptr null)
  %p2_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p2_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p2_0lit, %ArchxStr %p2_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p2_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p2_ta)
  %p2_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.2.2, i64 7, ptr null)
  %p2_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p2_c1, %ArchxStr %p2_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p2_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p2_2lit)
  %p2_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p2_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p2_c2, %ArchxStr %p2_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p2_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p2_tb)
  %p2_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.2.4, i64 1, ptr null)
  %p2_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p2_c3, %ArchxStr %p2_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p2_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p2_4lit)
  ret %ArchxStr %p2_c4
pat3:
  %p3_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.3.0, i64 36, ptr null)
  %p3_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p3_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p3_0lit, %ArchxStr %p3_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p3_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p3_ta)
  %p3_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.3.2, i64 7, ptr null)
  %p3_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p3_c1, %ArchxStr %p3_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p3_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p3_2lit)
  %p3_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p3_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p3_c2, %ArchxStr %p3_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p3_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p3_tb)
  %p3_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.3.4, i64 1, ptr null)
  %p3_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p3_c3, %ArchxStr %p3_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p3_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p3_4lit)
  ret %ArchxStr %p3_c4
pat4:
  %p4_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.4.0, i64 37, ptr null)
  %p4_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p4_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p4_0lit, %ArchxStr %p4_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p4_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p4_ta)
  %p4_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.4.2, i64 7, ptr null)
  %p4_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p4_c1, %ArchxStr %p4_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p4_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p4_2lit)
  %p4_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p4_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p4_c2, %ArchxStr %p4_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p4_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p4_tb)
  %p4_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.4.4, i64 1, ptr null)
  %p4_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p4_c3, %ArchxStr %p4_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p4_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p4_4lit)
  ret %ArchxStr %p4_c4
pat5:
  %p5_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.5.0, i64 36, ptr null)
  %p5_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p5_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p5_0lit, %ArchxStr %p5_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p5_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p5_ta)
  %p5_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.5.2, i64 7, ptr null)
  %p5_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p5_c1, %ArchxStr %p5_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p5_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p5_2lit)
  %p5_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p5_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p5_c2, %ArchxStr %p5_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p5_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p5_tb)
  %p5_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.5.4, i64 1, ptr null)
  %p5_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p5_c3, %ArchxStr %p5_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p5_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p5_4lit)
  ret %ArchxStr %p5_c4
pat6:
  %p6_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.6.0, i64 46, ptr null)
  %p6_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p6_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p6_0lit, %ArchxStr %p6_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p6_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p6_ta)
  %p6_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.6.2, i64 7, ptr null)
  %p6_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p6_c1, %ArchxStr %p6_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p6_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p6_2lit)
  %p6_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p6_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p6_c2, %ArchxStr %p6_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p6_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p6_tb)
  %p6_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.6.4, i64 1, ptr null)
  %p6_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p6_c3, %ArchxStr %p6_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p6_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p6_4lit)
  ret %ArchxStr %p6_c4
pat7:
  %p7_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.7.0, i64 36, ptr null)
  %p7_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p7_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p7_0lit, %ArchxStr %p7_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p7_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p7_ta)
  %p7_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.7.2, i64 7, ptr null)
  %p7_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p7_c1, %ArchxStr %p7_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p7_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p7_2lit)
  %p7_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p7_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p7_c2, %ArchxStr %p7_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p7_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p7_tb)
  %p7_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.7.4, i64 1, ptr null)
  %p7_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p7_c3, %ArchxStr %p7_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p7_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p7_4lit)
  ret %ArchxStr %p7_c4
pat8:
  %p8_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.8.0, i64 36, ptr null)
  %p8_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p8_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p8_0lit, %ArchxStr %p8_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p8_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p8_ta)
  %p8_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.8.2, i64 7, ptr null)
  %p8_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p8_c1, %ArchxStr %p8_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p8_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p8_2lit)
  %p8_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p8_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p8_c2, %ArchxStr %p8_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p8_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p8_tb)
  %p8_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.8.4, i64 1, ptr null)
  %p8_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p8_c3, %ArchxStr %p8_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p8_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p8_4lit)
  ret %ArchxStr %p8_c4
pat9:
  %p9_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.9.0, i64 36, ptr null)
  %p9_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p9_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p9_0lit, %ArchxStr %p9_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p9_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p9_ta)
  %p9_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.9.2, i64 7, ptr null)
  %p9_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p9_c1, %ArchxStr %p9_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p9_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p9_2lit)
  %p9_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p9_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p9_c2, %ArchxStr %p9_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p9_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p9_tb)
  %p9_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.9.4, i64 1, ptr null)
  %p9_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p9_c3, %ArchxStr %p9_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p9_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p9_4lit)
  ret %ArchxStr %p9_c4
pat10:
  %p10_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.10.0, i64 37, ptr null)
  %p10_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p10_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p10_0lit, %ArchxStr %p10_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p10_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p10_ta)
  %p10_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.10.2, i64 7, ptr null)
  %p10_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p10_c1, %ArchxStr %p10_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p10_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p10_2lit)
  %p10_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p10_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p10_c2, %ArchxStr %p10_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p10_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p10_tb)
  %p10_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.10.4, i64 1, ptr null)
  %p10_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p10_c3, %ArchxStr %p10_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p10_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p10_4lit)
  ret %ArchxStr %p10_c4
pat11:
  %p11_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.11.0, i64 37, ptr null)
  %p11_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p11_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p11_0lit, %ArchxStr %p11_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p11_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p11_ta)
  %p11_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.11.2, i64 7, ptr null)
  %p11_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p11_c1, %ArchxStr %p11_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p11_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p11_2lit)
  %p11_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p11_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p11_c2, %ArchxStr %p11_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p11_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p11_tb)
  %p11_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.11.4, i64 1, ptr null)
  %p11_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p11_c3, %ArchxStr %p11_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p11_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p11_4lit)
  ret %ArchxStr %p11_c4
pat20:
  %p20_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.20.0, i64 31, ptr null)
  %p20_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p20_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p20_0lit, %ArchxStr %p20_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p20_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p20_tb)
  %p20_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.20.2, i64 9, ptr null)
  %p20_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p20_c1, %ArchxStr %p20_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p20_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p20_2lit)
  ret %ArchxStr %p20_c2
pat21:
  %p21_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.21.0, i64 32, ptr null)
  %p21_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p21_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p21_0lit, %ArchxStr %p21_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p21_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p21_tb)
  %p21_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.21.2, i64 10, ptr null)
  %p21_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p21_c1, %ArchxStr %p21_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p21_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p21_2lit)
  ret %ArchxStr %p21_c2
pat22:
  %p22_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.22.0, i64 44, ptr null)
  %p22_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p22_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p22_0lit, %ArchxStr %p22_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p22_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p22_tb)
  %p22_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.22.2, i64 1, ptr null)
  %p22_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p22_c1, %ArchxStr %p22_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p22_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p22_2lit)
  ret %ArchxStr %p22_c2
pat23:
  %p23_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.23.0, i64 44, ptr null)
  %p23_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p23_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p23_0lit, %ArchxStr %p23_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p23_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p23_ta)
  %p23_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.23.2, i64 1, ptr null)
  %p23_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p23_c1, %ArchxStr %p23_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p23_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p23_2lit)
  ret %ArchxStr %p23_c2
pat24:
  %p24_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.24.0, i64 40, ptr null)
  %p24_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p24_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p24_0lit, %ArchxStr %p24_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p24_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p24_ta)
  %p24_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.24.2, i64 7, ptr null)
  %p24_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p24_c1, %ArchxStr %p24_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p24_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p24_2lit)
  %p24_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p24_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p24_c2, %ArchxStr %p24_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p24_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p24_tb)
  %p24_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.24.4, i64 1, ptr null)
  %p24_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p24_c3, %ArchxStr %p24_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p24_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p24_4lit)
  ret %ArchxStr %p24_c4
pat25:
  %p25_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.25.0, i64 40, ptr null)
  %p25_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p25_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p25_0lit, %ArchxStr %p25_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p25_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p25_ta)
  %p25_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.25.2, i64 7, ptr null)
  %p25_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p25_c1, %ArchxStr %p25_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p25_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p25_2lit)
  %p25_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p25_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p25_c2, %ArchxStr %p25_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p25_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p25_tb)
  %p25_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.25.4, i64 1, ptr null)
  %p25_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p25_c3, %ArchxStr %p25_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p25_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p25_4lit)
  ret %ArchxStr %p25_c4
pat26:
  %p26_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.26.0, i64 41, ptr null)
  %p26_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p26_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p26_0lit, %ArchxStr %p26_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p26_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p26_ta)
  %p26_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.26.2, i64 7, ptr null)
  %p26_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p26_c1, %ArchxStr %p26_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p26_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p26_2lit)
  %p26_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p26_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p26_c2, %ArchxStr %p26_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p26_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p26_tb)
  %p26_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.26.4, i64 1, ptr null)
  %p26_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p26_c3, %ArchxStr %p26_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p26_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p26_4lit)
  ret %ArchxStr %p26_c4
pat27:
  %p27_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.27.0, i64 41, ptr null)
  %p27_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p27_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p27_0lit, %ArchxStr %p27_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p27_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p27_ta)
  %p27_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.27.2, i64 7, ptr null)
  %p27_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p27_c1, %ArchxStr %p27_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p27_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p27_2lit)
  %p27_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p27_c3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p27_c2, %ArchxStr %p27_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p27_c2)
  call fastcc void @archx_str_drop(%ArchxStr %p27_tb)
  %p27_4lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.27.4, i64 1, ptr null)
  %p27_c4 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p27_c3, %ArchxStr %p27_4lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p27_c3)
  call fastcc void @archx_str_drop(%ArchxStr %p27_4lit)
  ret %ArchxStr %p27_c4
pat28:
  %p28_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.28.0, i64 31, ptr null)
  %p28_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p28_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p28_0lit, %ArchxStr %p28_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p28_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p28_ta)
  %p28_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.28.2, i64 1, ptr null)
  %p28_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p28_c1, %ArchxStr %p28_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p28_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p28_2lit)
  ret %ArchxStr %p28_c2
pat29:
  %p29_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.29.0, i64 31, ptr null)
  %p29_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p29_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p29_0lit, %ArchxStr %p29_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p29_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p29_ta)
  %p29_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.29.2, i64 1, ptr null)
  %p29_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p29_c1, %ArchxStr %p29_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p29_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p29_2lit)
  ret %ArchxStr %p29_c2
pat30:
  %p30_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.30.0, i64 1, ptr null)
  %p30_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p30_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p30_0lit, %ArchxStr %p30_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p30_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p30_ta)
  %p30_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.30.2, i64 29, ptr null)
  %p30_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p30_c1, %ArchxStr %p30_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p30_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p30_2lit)
  ret %ArchxStr %p30_c2
pat31:
  %p31_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.31.0, i64 45, ptr null)
  %p31_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p31_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p31_0lit, %ArchxStr %p31_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p31_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p31_tb)
  ret %ArchxStr %p31_c1
pat32:
  %p32_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.32.0, i64 38, ptr null)
  %p32_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p32_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p32_0lit, %ArchxStr %p32_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p32_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p32_tb)
  %p32_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.32.2, i64 1, ptr null)
  %p32_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p32_c1, %ArchxStr %p32_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p32_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p32_2lit)
  ret %ArchxStr %p32_c2
pat33:
  %p33_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.33.0, i64 16, ptr null)
  %p33_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p33_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p33_0lit, %ArchxStr %p33_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p33_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p33_ta)
  %p33_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.33.2, i64 14, ptr null)
  %p33_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p33_c1, %ArchxStr %p33_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p33_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p33_2lit)
  ret %ArchxStr %p33_c2
pat34:
  %p34_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.34.0, i64 18, ptr null)
  %p34_tb = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %b)
  %p34_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p34_0lit, %ArchxStr %p34_tb, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p34_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p34_tb)
  %p34_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.34.2, i64 32, ptr null)
  %p34_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p34_c1, %ArchxStr %p34_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p34_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p34_2lit)
  ret %ArchxStr %p34_c2
pat35:
  %p35_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.35.0, i64 51, ptr null)
  %p35_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p35_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p35_0lit, %ArchxStr %p35_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p35_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p35_ta)
  ret %ArchxStr %p35_c1
pat36:
  %p36_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.36.0, i64 18, ptr null)
  %p36_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p36_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p36_0lit, %ArchxStr %p36_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p36_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p36_ta)
  %p36_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.36.2, i64 1, ptr null)
  %p36_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p36_c1, %ArchxStr %p36_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p36_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p36_2lit)
  ret %ArchxStr %p36_c2
pat37:
  %p37_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.37.0, i64 1, ptr null)
  %p37_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p37_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p37_0lit, %ArchxStr %p37_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p37_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p37_ta)
  %p37_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.37.2, i64 24, ptr null)
  %p37_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p37_c1, %ArchxStr %p37_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p37_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p37_2lit)
  ret %ArchxStr %p37_c2
pat38:
  %p38_0lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.38.0, i64 1, ptr null)
  %p38_ta = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %a)
  %p38_c1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p38_0lit, %ArchxStr %p38_ta, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p38_0lit)
  call fastcc void @archx_str_drop(%ArchxStr %p38_ta)
  %p38_2lit = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.msg.38.2, i64 41, ptr null)
  %p38_c2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %p38_c1, %ArchxStr %p38_2lit, ptr null)
  call fastcc void @archx_str_drop(%ArchxStr %p38_c1)
  call fastcc void @archx_str_drop(%ArchxStr %p38_2lit)
  ret %ArchxStr %p38_c2
}

define private fastcc %ArchxAny @archx_any_from_big(%ArchxBig %b) {
entry:
  %v = extractvalue %ArchxBig %b, 0
  %h = extractvalue %ArchxBig %b, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %small.1, label %heap.2
small.1:
  %s0 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %v, 1
  br label %done.3
heap.2:
  %hi = ptrtoint ptr %h to i64
  %h0 = insertvalue %ArchxAny { i64 8, i64 0, i64 0 }, i64 %v, 1
  %h1 = insertvalue %ArchxAny %h0, i64 %hi, 2
  br label %done.3
done.3:
  %r = phi %ArchxAny [ %s0, %small.1 ], [ %h1, %heap.2 ]
  ret %ArchxAny %r
}

define private fastcc %ArchxBig @archx_any_to_big(%ArchxAny %v) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is8 = icmp eq i64 %tag, 8
  br i1 %is8, label %big.1, label %small.2
big.1:
  %hp = inttoptr i64 %w2 to ptr
  %b0 = insertvalue %ArchxBig poison, i64 %w1, 0
  %b1 = insertvalue %ArchxBig %b0, ptr %hp, 1
  ret %ArchxBig %b1
small.2:
  %s0 = insertvalue %ArchxBig poison, i64 %w1, 0
  %s1 = insertvalue %ArchxBig %s0, ptr null, 1
  ret %ArchxBig %s1
}

define private fastcc double @archx_any_to_f64(%ArchxAny %v) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %is_f = icmp eq i64 %tag, 3
  br i1 %is_f, label %flt.1, label %chk8.2
flt.1:
  %d = bitcast i64 %w1 to double
  ret double %d
chk8.2:
  %is8 = icmp eq i64 %tag, 8
  br i1 %is8, label %small.3, label %small.3
small.3:
  %s = sitofp i64 %w1 to double
  ret double %s
}

define private fastcc i64 @archx_any_ipow_checked(i64 %base, i64 %exp) {
entry:
  %ipo1_a1 = alloca i64, align 8
  %ipo2_a2 = alloca i64, align 8
  %ipo3_a3 = alloca i64, align 8
  store i64 1, ptr %ipo1_a1, align 8
  store i64 %base, ptr %ipo2_a2, align 8
  store i64 %exp, ptr %ipo3_a3, align 8
  br label %cond.1
cond.1:
  %ipo4 = load i64, ptr %ipo3_a3, align 8
  %ipo5 = icmp sgt i64 %ipo4, 0
  br i1 %ipo5, label %body.2, label %done.3
body.2:
  %ipo6 = load i64, ptr %ipo2_a2, align 8
  %ipo7 = load i64, ptr %ipo1_a1, align 8
  %ipo8 = and i64 %ipo4, 1
  %ipo9 = icmp ne i64 %ipo8, 0
  %ipo10 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %ipo7, i64 %ipo6)
  %ipo11 = extractvalue { i64, i1 } %ipo10, 0
  %ipo12 = extractvalue { i64, i1 } %ipo10, 1
  %ipo13 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %ipo6, i64 %ipo6)
  %ipo14 = extractvalue { i64, i1 } %ipo13, 0
  %ipo15 = extractvalue { i64, i1 } %ipo13, 1
  %ipo16 = select i1 %ipo9, i64 %ipo11, i64 %ipo7
  %ipo17 = lshr i64 %ipo4, 1
  %ipo18 = icmp ne i64 %ipo17, 0
  %ipo19 = and i1 %ipo9, %ipo12
  %ipo20 = and i1 %ipo18, %ipo15
  %ipo21 = or i1 %ipo19, %ipo20
  br i1 %ipo21, label %ovf.4, label %step.5
ovf.4:
  call fastcc void @archx_any_fail_static(i64 4, ptr @.any.msg.overflow, i64 16)
  ret i64 0
step.5:
  store i64 %ipo16, ptr %ipo1_a1, align 8
  store i64 %ipo14, ptr %ipo2_a2, align 8
  store i64 %ipo17, ptr %ipo3_a3, align 8
  br label %cond.1
done.3:
  %ipo22 = load i64, ptr %ipo1_a1, align 8
  ret i64 %ipo22
}

define private fastcc %ArchxAny @archx_any_wrap_list(%ArchxVec %vec) {
entry:
  %cell = call noalias align 16 ptr @malloc(i64 24)
  %isnull = icmp eq ptr %cell, null
  br i1 %isnull, label %oom.1, label %ok.2
oom.1:
  call void @archx_oom_fail()
  unreachable
ok.2:
  store %ArchxVec %vec, ptr %cell, align 8
  %pi = ptrtoint ptr %cell to i64
  %tagged = or i64 %pi, 1
  %r = insertvalue %ArchxAny { i64 5, i64 0, i64 0 }, i64 %tagged, 1
  ret %ArchxAny %r
}

define private fastcc %ArchxAny @archx_any_list_concat(%ArchxAny %a, %ArchxAny %b) {
entry:
  %alc1_a1 = alloca i64, align 8
  %alc9_a9 = alloca i64, align 8
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %ra = and i64 %wa1, -4
  %rb = and i64 %wb1, -4
  %lpa = inttoptr i64 %ra to ptr
  %lpb = inttoptr i64 %rb to ptr
  %va = load %ArchxVec, ptr %lpa, align 8
  %vb = load %ArchxVec, ptr %lpb, align 8
  %la = extractvalue %ArchxVec %va, 0
  %lb = extractvalue %ArchxVec %vb, 0
  %da = extractvalue %ArchxVec %va, 2
  %db = extractvalue %ArchxVec %vb, 2
  %total = add i64 %la, %lb
  %toobig = icmp ugt i64 %total, 140737488355328
  br i1 %toobig, label %oom.1, label %ok.2
oom.1:
  call void @archx_oom_fail()
  unreachable
ok.2:
  %bytes = mul i64 %total, 24
  %dst = call noalias align 16 ptr @malloc(i64 %bytes)
  %dnull = icmp eq ptr %dst, null
  br i1 %dnull, label %oom2.3, label %allocok.4
oom2.3:
  call void @archx_oom_fail()
  unreachable
allocok.4:
  store i64 0, ptr %alc1_a1, align 8
  br label %c1.5
c1.5:
  %alc2 = load i64, ptr %alc1_a1, align 8
  %alc3 = icmp slt i64 %alc2, %la
  br i1 %alc3, label %b1.6, label %d1.7
b1.6:
  %alc4 = getelementptr inbounds %ArchxAny, ptr %da, i64 %alc2
  %alc5 = load %ArchxAny, ptr %alc4, align 8
  %alc6 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %alc5)
  %alc7 = getelementptr inbounds %ArchxAny, ptr %dst, i64 %alc2
  store %ArchxAny %alc6, ptr %alc7, align 8
  %alc8 = add i64 %alc2, 1
  store i64 %alc8, ptr %alc1_a1, align 8
  br label %c1.5
d1.7:
  store i64 0, ptr %alc9_a9, align 8
  br label %c2.8
c2.8:
  %alc10 = load i64, ptr %alc9_a9, align 8
  %alc11 = icmp slt i64 %alc10, %lb
  br i1 %alc11, label %b2.9, label %d2.10
b2.9:
  %alc12 = getelementptr inbounds %ArchxAny, ptr %db, i64 %alc10
  %alc13 = load %ArchxAny, ptr %alc12, align 8
  %alc14 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %alc13)
  %alc15 = add i64 %la, %alc10
  %alc16 = getelementptr inbounds %ArchxAny, ptr %dst, i64 %alc15
  store %ArchxAny %alc14, ptr %alc16, align 8
  %alc17 = add i64 %alc10, 1
  store i64 %alc17, ptr %alc9_a9, align 8
  br label %c2.8
d2.10:
  %v0 = insertvalue %ArchxVec poison, i64 %total, 0
  %v1 = insertvalue %ArchxVec %v0, i64 %total, 1
  %v2 = insertvalue %ArchxVec %v1, ptr %dst, 2
  %out = call fastcc %ArchxAny @archx_any_wrap_list(%ArchxVec %v2)
  ret %ArchxAny %out
}

define private fastcc %ArchxAny @archx_any_list_repeat(%ArchxAny %list, i64 %count) {
entry:
  %alr1_a1 = alloca i64, align 8
  %w1 = extractvalue %ArchxAny %list, 1
  %raw = and i64 %w1, -4
  %cell = inttoptr i64 %raw to ptr
  %vec = load %ArchxVec, ptr %cell, align 8
  %len = extractvalue %ArchxVec %vec, 0
  %src = extractvalue %ArchxVec %vec, 2
  %ispos = icmp sgt i64 %count, 0
  br i1 %ispos, label %pos.1, label %empty.2
pos.1:
  %haslen = icmp sgt i64 %len, 0
  br i1 %haslen, label %build.3, label %empty.2
build.3:
  %total = mul i64 %len, %count
  %badcount = icmp sgt i64 %count, 140737488355328
  %badlen = icmp ugt i64 %total, 140737488355328
  %badmul = icmp slt i64 %total, 0
  %bad0 = or i1 %badcount, %badlen
  %bad = or i1 %bad0, %badmul
  br i1 %bad, label %oom.4, label %done.5
oom.4:
  call void @archx_oom_fail()
  unreachable
done.5:
  %bytes = mul i64 %total, 24
  %dst = call noalias align 16 ptr @malloc(i64 %bytes)
  %dnull = icmp eq ptr %dst, null
  br i1 %dnull, label %oom2.6, label %allocok.7
oom2.6:
  call void @archx_oom_fail()
  unreachable
allocok.7:
  store i64 0, ptr %alr1_a1, align 8
  br label %cond.8
cond.8:
  %alr2 = load i64, ptr %alr1_a1, align 8
  %alr3 = icmp slt i64 %alr2, %total
  br i1 %alr3, label %body.9, label %fin.10
body.9:
  %alr4 = srem i64 %alr2, %len
  %alr5 = getelementptr inbounds %ArchxAny, ptr %src, i64 %alr4
  %alr6 = load %ArchxAny, ptr %alr5, align 8
  %alr7 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %alr6)
  %alr8 = getelementptr inbounds %ArchxAny, ptr %dst, i64 %alr2
  store %ArchxAny %alr7, ptr %alr8, align 8
  %alr9 = add i64 %alr2, 1
  store i64 %alr9, ptr %alr1_a1, align 8
  br label %cond.8
fin.10:
  %v0 = insertvalue %ArchxVec poison, i64 %total, 0
  %v1 = insertvalue %ArchxVec %v0, i64 %total, 1
  %v2 = insertvalue %ArchxVec %v1, ptr %dst, 2
  %out = call fastcc %ArchxAny @archx_any_wrap_list(%ArchxVec %v2)
  ret %ArchxAny %out
empty.2:
  %e0 = insertvalue %ArchxVec poison, i64 0, 0
  %e1 = insertvalue %ArchxVec %e0, i64 0, 1
  %e2 = insertvalue %ArchxVec %e1, ptr null, 2
  %eo = call fastcc %ArchxAny @archx_any_wrap_list(%ArchxVec %e2)
  ret %ArchxAny %eo
}

define private fastcc %ArchxAny @archx_any_set_op(%ArchxAny %a, %ArchxAny %b, i64 %op, ptr %reg) {
entry:
  %aso4_a4 = alloca i64, align 8
  %aso11_a11 = alloca i64, align 8
  %aso19_a19 = alloca i64, align 8
  %aso28_a28 = alloca i64, align 8
  %aso37_a37 = alloca i64, align 8
  %aso46_a46 = alloca i64, align 8
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %ra = and i64 %wa1, -4
  %rb = and i64 %wb1, -4
  %ha = inttoptr i64 %ra to ptr
  %hb = inttoptr i64 %rb to ptr
  %la = load i64, ptr %ha, align 8
  %lb = load i64, ptr %hb, align 8
  %akp = getelementptr inbounds %ArchxDictHdr, ptr %ha, i32 0, i32 5
  %bkp = getelementptr inbounds %ArchxDictHdr, ptr %hb, i32 0, i32 5
  %akeys = load ptr, ptr %akp, align 8
  %bkeys = load ptr, ptr %bkp, align 8
  %set = call fastcc i64 @archx_dict_new(i64 6146, ptr %reg)
  %aso1 = icmp eq i64 %op, 2
  br i1 %aso1, label %union.1, label %notu.4
notu.4:
  %aso2 = icmp eq i64 %op, 1
  br i1 %aso2, label %inter.2, label %noti.5
noti.5:
  %aso3 = icmp eq i64 %op, 3
  br i1 %aso3, label %xor.3, label %inter.2
union.1:
  store i64 0, ptr %aso4_a4, align 8
  br label %icond.7
icond.7:
  %aso5 = load i64, ptr %aso4_a4, align 8
  %aso6 = icmp slt i64 %aso5, %la
  br i1 %aso6, label %ibody.8, label %idone.10
ibody.8:
  %aso7 = getelementptr inbounds %ArchxAny, ptr %akeys, i64 %aso5
  %aso8 = load %ArchxAny, ptr %aso7, align 8
  %aso9 = call fastcc { i64, i1 } @archx_dict_upsert_any(i64 %set, %ArchxAny %aso8)
  br label %istep.9
istep.9:
  %aso10 = add i64 %aso5, 1
  store i64 %aso10, ptr %aso4_a4, align 8
  br label %icond.7
idone.10:
  store i64 0, ptr %aso11_a11, align 8
  br label %icond.11
icond.11:
  %aso12 = load i64, ptr %aso11_a11, align 8
  %aso13 = icmp slt i64 %aso12, %lb
  br i1 %aso13, label %ibody.12, label %idone.14
ibody.12:
  %aso14 = getelementptr inbounds %ArchxAny, ptr %bkeys, i64 %aso12
  %aso15 = load %ArchxAny, ptr %aso14, align 8
  %aso16 = call fastcc { i64, i1 } @archx_dict_upsert_any(i64 %set, %ArchxAny %aso15)
  br label %istep.13
istep.13:
  %aso17 = add i64 %aso12, 1
  store i64 %aso17, ptr %aso11_a11, align 8
  br label %icond.11
idone.14:
  %us0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %set, 1
  ret %ArchxAny %us0
inter.2:
  %aso18 = icmp eq i64 %op, 0
  br i1 %aso18, label %diff_body.16, label %inter_body.15
inter_body.15:
  store i64 0, ptr %aso19_a19, align 8
  br label %icond.17
icond.17:
  %aso20 = load i64, ptr %aso19_a19, align 8
  %aso21 = icmp slt i64 %aso20, %la
  br i1 %aso21, label %ibody.18, label %idone.20
ibody.18:
  %aso22 = getelementptr inbounds %ArchxAny, ptr %akeys, i64 %aso20
  %aso23 = load %ArchxAny, ptr %aso22, align 8
  %aso24 = call fastcc i64 @archx_dict_lookup_any(i64 %wb1, %ArchxAny %aso23)
  %aso25 = icmp sge i64 %aso24, 0
  br i1 %aso25, label %do.21, label %skip.22
do.21:
  %aso26 = call fastcc { i64, i1 } @archx_dict_upsert_any(i64 %set, %ArchxAny %aso23)
  br label %istep.19
skip.22:
  br label %istep.19
istep.19:
  %aso27 = add i64 %aso20, 1
  store i64 %aso27, ptr %aso19_a19, align 8
  br label %icond.17
idone.20:
  %is0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %set, 1
  ret %ArchxAny %is0
diff_body.16:
  store i64 0, ptr %aso28_a28, align 8
  br label %icond.23
icond.23:
  %aso29 = load i64, ptr %aso28_a28, align 8
  %aso30 = icmp slt i64 %aso29, %la
  br i1 %aso30, label %ibody.24, label %idone.26
ibody.24:
  %aso31 = getelementptr inbounds %ArchxAny, ptr %akeys, i64 %aso29
  %aso32 = load %ArchxAny, ptr %aso31, align 8
  %aso33 = call fastcc i64 @archx_dict_lookup_any(i64 %wb1, %ArchxAny %aso32)
  %aso34 = icmp sge i64 %aso33, 0
  br i1 %aso34, label %skip.28, label %do.27
do.27:
  %aso35 = call fastcc { i64, i1 } @archx_dict_upsert_any(i64 %set, %ArchxAny %aso32)
  br label %istep.25
skip.28:
  br label %istep.25
istep.25:
  %aso36 = add i64 %aso29, 1
  store i64 %aso36, ptr %aso28_a28, align 8
  br label %icond.23
idone.26:
  %ds0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %set, 1
  ret %ArchxAny %ds0
xor.3:
  store i64 0, ptr %aso37_a37, align 8
  br label %icond.29
icond.29:
  %aso38 = load i64, ptr %aso37_a37, align 8
  %aso39 = icmp slt i64 %aso38, %la
  br i1 %aso39, label %ibody.30, label %idone.32
ibody.30:
  %aso40 = getelementptr inbounds %ArchxAny, ptr %akeys, i64 %aso38
  %aso41 = load %ArchxAny, ptr %aso40, align 8
  %aso42 = call fastcc i64 @archx_dict_lookup_any(i64 %wb1, %ArchxAny %aso41)
  %aso43 = icmp sge i64 %aso42, 0
  br i1 %aso43, label %skip.34, label %do.33
do.33:
  %aso44 = call fastcc { i64, i1 } @archx_dict_upsert_any(i64 %set, %ArchxAny %aso41)
  br label %istep.31
skip.34:
  br label %istep.31
istep.31:
  %aso45 = add i64 %aso38, 1
  store i64 %aso45, ptr %aso37_a37, align 8
  br label %icond.29
idone.32:
  store i64 0, ptr %aso46_a46, align 8
  br label %icond.35
icond.35:
  %aso47 = load i64, ptr %aso46_a46, align 8
  %aso48 = icmp slt i64 %aso47, %lb
  br i1 %aso48, label %ibody.36, label %idone.38
ibody.36:
  %aso49 = getelementptr inbounds %ArchxAny, ptr %bkeys, i64 %aso47
  %aso50 = load %ArchxAny, ptr %aso49, align 8
  %aso51 = call fastcc i64 @archx_dict_lookup_any(i64 %wa1, %ArchxAny %aso50)
  %aso52 = icmp sge i64 %aso51, 0
  br i1 %aso52, label %skip.40, label %do.39
do.39:
  %aso53 = call fastcc { i64, i1 } @archx_dict_upsert_any(i64 %set, %ArchxAny %aso50)
  br label %istep.37
skip.40:
  br label %istep.37
istep.37:
  %aso54 = add i64 %aso47, 1
  store i64 %aso54, ptr %aso46_a46, align 8
  br label %icond.35
idone.38:
  %xs0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %set, 1
  ret %ArchxAny %xs0
finish.6:
  ret %ArchxAny zeroinitializer
}

define private fastcc i1 @archx_any_eq(%ArchxAny %a, %ArchxAny %b) {
entry:
  %aeq52_a52 = alloca i64, align 8
  %aeq65_a65 = alloca i64, align 8
  %ta = extractvalue %ArchxAny %a, 0
  %tb = extractvalue %ArchxAny %b, 0
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %aeq1 = icmp uge i64 %ta, 1
  %aeq2 = icmp ule i64 %ta, 3
  %aeq3 = and i1 %aeq1, %aeq2
  %aeq4 = icmp eq i64 %ta, 8
  %aeq5 = or i1 %aeq3, %aeq4
  %aeq6 = icmp uge i64 %tb, 1
  %aeq7 = icmp ule i64 %tb, 3
  %aeq8 = and i1 %aeq6, %aeq7
  %aeq9 = icmp eq i64 %tb, 8
  %aeq10 = or i1 %aeq8, %aeq9
  %aeq11 = and i1 %aeq5, %aeq10
  br i1 %aeq11, label %num.1, label %same.2
num.1:
  %aeq12 = icmp eq i64 %ta, 8
  %aeq13 = icmp eq i64 %tb, 8
  %aeq14 = or i1 %aeq12, %aeq13
  br i1 %aeq14, label %num_big.3, label %num_chkflt.4
num_big.3:
  %aeq15 = icmp eq i64 %ta, 3
  %aeq16 = icmp eq i64 %tb, 3
  %aeq17 = or i1 %aeq15, %aeq16
  br i1 %aeq17, label %big_flt.5, label %big_int.6
big_flt.5:
  br i1 %aeq15, label %a_flt.7, label %b_flt.8
a_flt.7:
  %aeq18 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)
  %aeq19 = bitcast i64 %wa1 to double
  %aeq20 = call fastcc i64 @archx_bigint_cmp_f64(%ArchxBig %aeq18, double %aeq19)
  %aeq21 = icmp eq i64 %aeq20, 0
  ret i1 %aeq21
b_flt.8:
  %aeq22 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)
  %aeq23 = bitcast i64 %wb1 to double
  %aeq24 = call fastcc i64 @archx_bigint_cmp_f64(%ArchxBig %aeq22, double %aeq23)
  %aeq25 = icmp eq i64 %aeq24, 0
  ret i1 %aeq25
big_int.6:
  %aeq26 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)
  %aeq27 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)
  %aeq28 = call fastcc i64 @archx_bigint_cmp(%ArchxBig %aeq26, %ArchxBig %aeq27)
  %aeq29 = icmp eq i64 %aeq28, 0
  ret i1 %aeq29
num_chkflt.4:
  %aeq30 = icmp eq i64 %ta, 3
  %aeq31 = icmp eq i64 %tb, 3
  %aeq32 = or i1 %aeq30, %aeq31
  br i1 %aeq32, label %num_flt.9, label %num_int.10
num_flt.9:
  %aeq33 = and i1 %aeq30, %aeq31
  br i1 %aeq33, label %ff.11, label %mf.12
ff.11:
  %aeq34 = bitcast i64 %wa1 to double
  %aeq35 = bitcast i64 %wb1 to double
  %aeq36 = fcmp oeq double %aeq34, %aeq35
  ret i1 %aeq36
mf.12:
  br i1 %aeq30, label %a_float.13, label %b_float.14
a_float.13:
  %aeq37 = bitcast i64 %wa1 to double
  %aeq38 = call fastcc i64 @archx_cmp_i64_f64(i64 %wb1, double %aeq37)
  %aeq39 = icmp eq i64 %aeq38, 0
  ret i1 %aeq39
b_float.14:
  %aeq40 = bitcast i64 %wb1 to double
  %aeq41 = call fastcc i64 @archx_cmp_i64_f64(i64 %wa1, double %aeq40)
  %aeq42 = icmp eq i64 %aeq41, 0
  ret i1 %aeq42
num_int.10:
  %aeq43 = icmp eq i64 %wa1, %wb1
  ret i1 %aeq43
same.2:
  %aeq44 = icmp eq i64 %ta, %tb
  br i1 %aeq44, label %by_tag.15, label %ret_f.16
ret_f.16:
  ret i1 false
by_tag.15:
  %aeq45 = icmp eq i64 %ta, 0
  br i1 %aeq45, label %ret_t.18, label %chk_str.17
ret_t.18:
  ret i1 true
chk_str.17:
  %aeq46 = icmp eq i64 %ta, 4
  br i1 %aeq46, label %eq_str.19, label %chk_list.20
eq_str.19:
  %sa2 = extractvalue %ArchxAny %a, 2
  %sb2 = extractvalue %ArchxAny %b, 2
  %sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0
  %sa1 = insertvalue %ArchxStr %sa0, i64 %sa2, 1
  %sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0
  %sb1 = insertvalue %ArchxStr %sb0, i64 %sb2, 1
  %aeq47 = call fastcc i1 @archx_str_eq(%ArchxStr %sa1, %ArchxStr %sb1)
  ret i1 %aeq47
chk_list.20:
  %aeq48 = icmp eq i64 %ta, 5
  %aeq49 = icmp eq i64 %ta, 10
  %aeq50 = or i1 %aeq48, %aeq49
  br i1 %aeq50, label %eq_list.21, label %chk_ds.22
eq_list.21:
  %lra = and i64 %wa1, -4
  %lrb = and i64 %wb1, -4
  %lpa = inttoptr i64 %lra to ptr
  %lpb = inttoptr i64 %lrb to ptr
  %lva = load %ArchxVec, ptr %lpa, align 8
  %lvb = load %ArchxVec, ptr %lpb, align 8
  %lla = extractvalue %ArchxVec %lva, 0
  %llb = extractvalue %ArchxVec %lvb, 0
  %aeq51 = icmp eq i64 %lla, %llb
  br i1 %aeq51, label %leq_init.23, label %leq_false.24
leq_false.24:
  ret i1 false
leq_init.23:
  %lda = extractvalue %ArchxVec %lva, 2
  %ldb = extractvalue %ArchxVec %lvb, 2
  store i64 0, ptr %aeq52_a52, align 8
  br label %leq_cond.25
leq_cond.25:
  %aeq53 = load i64, ptr %aeq52_a52, align 8
  %aeq54 = icmp slt i64 %aeq53, %lla
  br i1 %aeq54, label %leq_body.26, label %leq_true.28
leq_body.26:
  %aeq55 = getelementptr inbounds %ArchxAny, ptr %lda, i64 %aeq53
  %aeq56 = load %ArchxAny, ptr %aeq55, align 8
  %aeq57 = getelementptr inbounds %ArchxAny, ptr %ldb, i64 %aeq53
  %aeq58 = load %ArchxAny, ptr %aeq57, align 8
  %aeq59 = call fastcc i1 @archx_any_eq(%ArchxAny %aeq56, %ArchxAny %aeq58)
  br i1 %aeq59, label %leq_next.27, label %leq_false.24
leq_next.27:
  %aeq60 = add i64 %aeq53, 1
  store i64 %aeq60, ptr %aeq52_a52, align 8
  br label %leq_cond.25
leq_true.28:
  ret i1 true
chk_ds.22:
  %aeq61 = icmp eq i64 %ta, 6
  %aeq62 = icmp eq i64 %ta, 7
  %aeq63 = or i1 %aeq61, %aeq62
  br i1 %aeq63, label %eq_ds.29, label %chk_fn.30
eq_ds.29:
  %dra = and i64 %wa1, -4
  %drb = and i64 %wb1, -4
  %dha = inttoptr i64 %dra to ptr
  %dhb = inttoptr i64 %drb to ptr
  %dla = load i64, ptr %dha, align 8
  %dlb = load i64, ptr %dhb, align 8
  %aeq64 = icmp eq i64 %dla, %dlb
  br i1 %aeq64, label %deq_init.31, label %deq_false.32
deq_false.32:
  ret i1 false
deq_init.31:
  %akp_p = getelementptr inbounds %ArchxDictHdr, ptr %dha, i32 0, i32 5
  %avp_p = getelementptr inbounds %ArchxDictHdr, ptr %dha, i32 0, i32 6
  %bvp_p = getelementptr inbounds %ArchxDictHdr, ptr %dhb, i32 0, i32 6
  %akeys = load ptr, ptr %akp_p, align 8
  %avals = load ptr, ptr %avp_p, align 8
  %bvals = load ptr, ptr %bvp_p, align 8
  store i64 0, ptr %aeq65_a65, align 8
  br label %deq_cond.33
deq_cond.33:
  %aeq66 = load i64, ptr %aeq65_a65, align 8
  %aeq67 = icmp slt i64 %aeq66, %dla
  br i1 %aeq67, label %deq_body.34, label %deq_true.36
deq_body.34:
  %aeq68 = getelementptr inbounds %ArchxAny, ptr %akeys, i64 %aeq66
  %aeq69 = load %ArchxAny, ptr %aeq68, align 8
  %aeq70 = call fastcc i64 @archx_dict_lookup_any(i64 %wb1, %ArchxAny %aeq69)
  %aeq71 = icmp sge i64 %aeq70, 0
  br i1 %aeq71, label %deq_chkval.37, label %deq_false.32
deq_chkval.37:
  br i1 %aeq61, label %deq_val.38, label %deq_next.35
deq_val.38:
  %aeq72 = getelementptr inbounds %ArchxAny, ptr %avals, i64 %aeq66
  %aeq73 = load %ArchxAny, ptr %aeq72, align 8
  %aeq74 = getelementptr inbounds %ArchxAny, ptr %bvals, i64 %aeq70
  %aeq75 = load %ArchxAny, ptr %aeq74, align 8
  %aeq76 = call fastcc i1 @archx_any_eq(%ArchxAny %aeq73, %ArchxAny %aeq75)
  br i1 %aeq76, label %deq_next.35, label %deq_false.32
deq_next.35:
  %aeq77 = add i64 %aeq66, 1
  store i64 %aeq77, ptr %aeq65_a65, align 8
  br label %deq_cond.33
deq_true.36:
  ret i1 true
chk_fn.30:
  %aeq78 = icmp eq i64 %ta, 9
  br i1 %aeq78, label %eq_fn.39, label %eq_other.40
eq_fn.39:
  %aeq79 = icmp eq i64 %wa1, %wb1
  ret i1 %aeq79
eq_other.40:
  %aeq80 = icmp eq i64 %ta, 11
  br i1 %aeq80, label %eq_user.41, label %eq_chk_boxed.42
eq_user.41:
  %ua2 = extractvalue %ArchxAny %a, 2
  %ub2 = extractvalue %ArchxAny %b, 2
  %aeq81 = icmp eq i64 %ua2, %ub2
  %aeq82 = icmp eq i64 %wa1, %wb1
  %aeq83 = and i1 %aeq81, %aeq82
  ret i1 %aeq83
eq_chk_boxed.42:
  %aeq84 = icmp eq i64 %ta, 12
  br i1 %aeq84, label %eq_boxed.43, label %eq_false.44
eq_boxed.43:
  %b12ra = and i64 %wa1, -4
  %b12rb = and i64 %wb1, -4
  %b12ca = inttoptr i64 %b12ra to ptr
  %b12cb = inttoptr i64 %b12rb to ptr
  %b12oa = load ptr, ptr %b12ca, align 8
  %b12ob = load ptr, ptr %b12cb, align 8
  %aeq85 = icmp eq ptr %b12oa, %b12ob
  ret i1 %aeq85
eq_false.44:
  ret i1 false
}

define private fastcc %ArchxAny @archx_any_binop(%ArchxAny %a, %ArchxAny %b, i64 %op, ptr %reg) {
entry:
  %abp371_a371 = alloca i64, align 8
  %abp390_a390 = alloca i64, align 8
  %ta = extractvalue %ArchxAny %a, 0
  %tb = extractvalue %ArchxAny %b, 0
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %wa2 = extractvalue %ArchxAny %a, 2
  %wb2 = extractvalue %ArchxAny %b, 2
  switch i64 %op, label %op_bad [
    i64 0, label %op0
    i64 1, label %op1
    i64 2, label %op2
    i64 3, label %op3
    i64 4, label %op4
    i64 5, label %op5
    i64 6, label %op6
    i64 7, label %op7
    i64 8, label %op8
    i64 9, label %op9
    i64 10, label %op10
    i64 11, label %op11
  ]
op0:
  %abp1 = icmp uge i64 %ta, 1
  %abp2 = icmp ule i64 %ta, 3
  %abp3 = and i1 %abp1, %abp2
  %abp4 = icmp eq i64 %ta, 8
  %abp5 = or i1 %abp3, %abp4
  %abp6 = icmp uge i64 %tb, 1
  %abp7 = icmp ule i64 %tb, 3
  %abp8 = and i1 %abp6, %abp7
  %abp9 = icmp eq i64 %tb, 8
  %abp10 = or i1 %abp8, %abp9
  %abp11 = and i1 %abp5, %abp10
  br i1 %abp11, label %num.1, label %other.2
num.1:
  %abp12 = icmp eq i64 %ta, 3
  %abp13 = icmp eq i64 %tb, 3
  %abp14 = or i1 %abp12, %abp13
  br i1 %abp14, label %flt.3, label %int.4
flt.3:
  %abp15 = call fastcc double @archx_any_to_f64(%ArchxAny %a)
  %abp16 = call fastcc double @archx_any_to_f64(%ArchxAny %b)
  %abp17 = fadd double %abp15, %abp16
  %abp18 = bitcast double %abp17 to i64
  %abp19 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %abp18, 1
  ret %ArchxAny %abp19
int.4:
  %abp20 = icmp eq i64 %ta, 8
  %abp21 = icmp eq i64 %tb, 8
  %abp22 = or i1 %abp20, %abp21
  br i1 %abp22, label %big.5, label %small.6
big.5:
  %abp23 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)
  %abp24 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)
  %abp25 = call fastcc %ArchxBig @archx_bigint_add(%ArchxBig %abp23, %ArchxBig %abp24)
  %abp26 = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig %abp25)
  ret %ArchxAny %abp26
small.6:
  %abp27 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %wa1, i64 %wb1)
  %abp28 = extractvalue { i64, i1 } %abp27, 0
  %abp29 = extractvalue { i64, i1 } %abp27, 1
  br i1 %abp29, label %ovf.7, label %ok.8
ovf.7:
  call fastcc void @archx_any_fail_static(i64 4, ptr @.any.msg.overflow, i64 16)
  ret %ArchxAny zeroinitializer
ok.8:
  %abp30 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %abp28, 1
  ret %ArchxAny %abp30
other.2:
  %abp31 = icmp eq i64 %ta, 4
  %abp32 = icmp eq i64 %tb, 4
  %abp33 = and i1 %abp31, %abp32
  br i1 %abp33, label %str.9, label %chk_list.10
str.9:
  %sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0
  %sa1 = insertvalue %ArchxStr %sa0, i64 %wa2, 1
  %sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0
  %sb1 = insertvalue %ArchxStr %sb0, i64 %wb2, 1
  %abp34 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %sa1, %ArchxStr %sb1, ptr %reg)
  %abp35 = extractvalue %ArchxStr %abp34, 0
  %abp36 = extractvalue %ArchxStr %abp34, 1
  %abp37 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %abp35, 1
  %abp38 = insertvalue %ArchxAny %abp37, i64 %abp36, 2
  ret %ArchxAny %abp38
chk_list.10:
  %abp39 = icmp eq i64 %ta, 5
  %abp40 = icmp eq i64 %tb, 5
  %abp41 = and i1 %abp39, %abp40
  br i1 %abp41, label %list.11, label %err.12
list.11:
  %abp42 = call fastcc %ArchxAny @archx_any_list_concat(%ArchxAny %a, %ArchxAny %b)
  ret %ArchxAny %abp42
err.12:
  %abp43 = select i1 %abp31, i64 20, i64 0
  %abp44 = select i1 %abp39, i64 21, i64 %abp43
  %abp45 = call fastcc %ArchxStr @archx_any_error_msg(i64 %abp44, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp45)
  ret %ArchxAny zeroinitializer
op1:
  %abp46 = icmp uge i64 %ta, 1
  %abp47 = icmp ule i64 %ta, 3
  %abp48 = and i1 %abp46, %abp47
  %abp49 = icmp eq i64 %ta, 8
  %abp50 = or i1 %abp48, %abp49
  %abp51 = icmp uge i64 %tb, 1
  %abp52 = icmp ule i64 %tb, 3
  %abp53 = and i1 %abp51, %abp52
  %abp54 = icmp eq i64 %tb, 8
  %abp55 = or i1 %abp53, %abp54
  %abp56 = and i1 %abp50, %abp55
  br i1 %abp56, label %num.13, label %other.14
num.13:
  %abp57 = icmp eq i64 %ta, 3
  %abp58 = icmp eq i64 %tb, 3
  %abp59 = or i1 %abp57, %abp58
  br i1 %abp59, label %flt.15, label %int.16
flt.15:
  %abp60 = call fastcc double @archx_any_to_f64(%ArchxAny %a)
  %abp61 = call fastcc double @archx_any_to_f64(%ArchxAny %b)
  %abp62 = fsub double %abp60, %abp61
  %abp63 = bitcast double %abp62 to i64
  %abp64 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %abp63, 1
  ret %ArchxAny %abp64
int.16:
  %abp65 = icmp eq i64 %ta, 8
  %abp66 = icmp eq i64 %tb, 8
  %abp67 = or i1 %abp65, %abp66
  br i1 %abp67, label %big.17, label %small.18
big.17:
  %abp68 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)
  %abp69 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)
  %abp70 = call fastcc %ArchxBig @archx_bigint_sub(%ArchxBig %abp68, %ArchxBig %abp69)
  %abp71 = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig %abp70)
  ret %ArchxAny %abp71
small.18:
  %abp72 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 %wa1, i64 %wb1)
  %abp73 = extractvalue { i64, i1 } %abp72, 0
  %abp74 = extractvalue { i64, i1 } %abp72, 1
  br i1 %abp74, label %ovf.19, label %ok.20
ovf.19:
  call fastcc void @archx_any_fail_static(i64 4, ptr @.any.msg.overflow, i64 16)
  ret %ArchxAny zeroinitializer
ok.20:
  %abp75 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %abp73, 1
  ret %ArchxAny %abp75
other.14:
  %abp76 = icmp eq i64 %ta, 7
  %abp77 = icmp eq i64 %tb, 7
  %abp78 = and i1 %abp76, %abp77
  br i1 %abp78, label %set.21, label %err.22
set.21:
  %abp79 = call fastcc %ArchxAny @archx_any_set_op(%ArchxAny %a, %ArchxAny %b, i64 0, ptr %reg)
  ret %ArchxAny %abp79
err.22:
  %abp80 = call fastcc %ArchxStr @archx_any_error_msg(i64 1, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp80)
  ret %ArchxAny zeroinitializer
op2:
  %abp81 = icmp uge i64 %ta, 1
  %abp82 = icmp ule i64 %ta, 3
  %abp83 = and i1 %abp81, %abp82
  %abp84 = icmp eq i64 %ta, 8
  %abp85 = or i1 %abp83, %abp84
  %abp86 = icmp uge i64 %tb, 1
  %abp87 = icmp ule i64 %tb, 3
  %abp88 = and i1 %abp86, %abp87
  %abp89 = icmp eq i64 %tb, 8
  %abp90 = or i1 %abp88, %abp89
  %abp91 = and i1 %abp85, %abp90
  br i1 %abp91, label %num.23, label %other.24
num.23:
  %abp92 = icmp eq i64 %ta, 3
  %abp93 = icmp eq i64 %tb, 3
  %abp94 = or i1 %abp92, %abp93
  br i1 %abp94, label %flt.25, label %int.26
flt.25:
  %abp95 = call fastcc double @archx_any_to_f64(%ArchxAny %a)
  %abp96 = call fastcc double @archx_any_to_f64(%ArchxAny %b)
  %abp97 = fmul double %abp95, %abp96
  %abp98 = bitcast double %abp97 to i64
  %abp99 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %abp98, 1
  ret %ArchxAny %abp99
int.26:
  %abp100 = icmp eq i64 %ta, 8
  %abp101 = icmp eq i64 %tb, 8
  %abp102 = or i1 %abp100, %abp101
  br i1 %abp102, label %big.27, label %small.28
big.27:
  %abp103 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)
  %abp104 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)
  %abp105 = call fastcc %ArchxBig @archx_bigint_mul(%ArchxBig %abp103, %ArchxBig %abp104)
  %abp106 = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig %abp105)
  ret %ArchxAny %abp106
small.28:
  %abp107 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %wa1, i64 %wb1)
  %abp108 = extractvalue { i64, i1 } %abp107, 0
  %abp109 = extractvalue { i64, i1 } %abp107, 1
  br i1 %abp109, label %ovf.29, label %ok.30
ovf.29:
  call fastcc void @archx_any_fail_static(i64 4, ptr @.any.msg.overflow, i64 16)
  ret %ArchxAny zeroinitializer
ok.30:
  %abp110 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %abp108, 1
  ret %ArchxAny %abp110
other.24:
  %abp111 = icmp eq i64 %tb, 1
  %abp112 = icmp eq i64 %tb, 2
  %abp113 = or i1 %abp111, %abp112
  %abp114 = icmp eq i64 %ta, 1
  %abp115 = icmp eq i64 %ta, 2
  %abp116 = or i1 %abp114, %abp115
  %abp117 = icmp eq i64 %ta, 4
  %abp118 = icmp eq i64 %tb, 4
  %abp119 = icmp eq i64 %ta, 5
  %abp120 = icmp eq i64 %tb, 5
  %abp121 = and i1 %abp117, %abp113
  %abp122 = and i1 %abp118, %abp116
  %abp123 = or i1 %abp121, %abp122
  br i1 %abp123, label %strrepeat.31, label %chk_list.32
strrepeat.31:
  br i1 %abp121, label %a_str.33, label %b_str.34
a_str.33:
  %rsa0 = insertvalue %ArchxStr poison, i64 %wa1, 0
  %rsa1 = insertvalue %ArchxStr %rsa0, i64 %wa2, 1
  %abp124 = call fastcc %ArchxStr @archx_str_repeat(%ArchxStr %rsa1, i64 %wb1, ptr %reg)
  %abp125 = extractvalue %ArchxStr %abp124, 0
  %abp126 = extractvalue %ArchxStr %abp124, 1
  %abp127 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %abp125, 1
  %abp128 = insertvalue %ArchxAny %abp127, i64 %abp126, 2
  ret %ArchxAny %abp128
b_str.34:
  %rsb0 = insertvalue %ArchxStr poison, i64 %wb1, 0
  %rsb1 = insertvalue %ArchxStr %rsb0, i64 %wb2, 1
  %abp129 = call fastcc %ArchxStr @archx_str_repeat(%ArchxStr %rsb1, i64 %wa1, ptr %reg)
  %abp130 = extractvalue %ArchxStr %abp129, 0
  %abp131 = extractvalue %ArchxStr %abp129, 1
  %abp132 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %abp130, 1
  %abp133 = insertvalue %ArchxAny %abp132, i64 %abp131, 2
  ret %ArchxAny %abp133
chk_list.32:
  %abp134 = and i1 %abp119, %abp113
  %abp135 = and i1 %abp120, %abp116
  %abp136 = or i1 %abp134, %abp135
  br i1 %abp136, label %listrepeat.35, label %err.36
listrepeat.35:
  br i1 %abp134, label %a_list.37, label %b_list.38
a_list.37:
  %abp137 = call fastcc %ArchxAny @archx_any_list_repeat(%ArchxAny %a, i64 %wb1)
  ret %ArchxAny %abp137
b_list.38:
  %abp138 = call fastcc %ArchxAny @archx_any_list_repeat(%ArchxAny %b, i64 %wa1)
  ret %ArchxAny %abp138
err.36:
  %abp139 = or i1 %abp117, %abp119
  %abp140 = or i1 %abp118, %abp120
  %abp141 = select i1 %abp140, i64 23, i64 0
  %abp142 = select i1 %abp139, i64 22, i64 %abp141
  %abp143 = call fastcc %ArchxStr @archx_any_error_msg(i64 %abp142, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp143)
  ret %ArchxAny zeroinitializer
op3:
  %abp144 = icmp uge i64 %ta, 1
  %abp145 = icmp ule i64 %ta, 3
  %abp146 = and i1 %abp144, %abp145
  %abp147 = icmp eq i64 %ta, 8
  %abp148 = or i1 %abp146, %abp147
  %abp149 = icmp uge i64 %tb, 1
  %abp150 = icmp ule i64 %tb, 3
  %abp151 = and i1 %abp149, %abp150
  %abp152 = icmp eq i64 %tb, 8
  %abp153 = or i1 %abp151, %abp152
  %abp154 = and i1 %abp148, %abp153
  br i1 %abp154, label %num.39, label %err.40
num.39:
  %abp155 = icmp eq i64 %ta, 3
  %abp156 = icmp eq i64 %tb, 3
  %abp157 = icmp eq i64 %ta, 8
  %abp158 = icmp eq i64 %tb, 8
  %abp159 = or i1 %abp155, %abp156
  %abp160 = or i1 %abp157, %abp158
  %abp161 = or i1 %abp159, %abp160
  br i1 %abp161, label %flt.41, label %int.42
flt.41:
  %abp162 = call fastcc double @archx_any_to_f64(%ArchxAny %a)
  %abp163 = call fastcc double @archx_any_to_f64(%ArchxAny %b)
  %abp164 = fcmp oeq double %abp163, 0.0
  br i1 %abp164, label %zero.43, label %ok.44
zero.43:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.divzero, i64 16)
  ret %ArchxAny zeroinitializer
ok.44:
  %abp165 = fdiv double %abp162, %abp163
  %abp166 = bitcast double %abp165 to i64
  %abp167 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %abp166, 1
  ret %ArchxAny %abp167
int.42:
  %abp168 = icmp eq i64 %wb1, 0
  br i1 %abp168, label %zero.45, label %ok.46
zero.45:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.divzero, i64 16)
  ret %ArchxAny zeroinitializer
ok.46:
  %abp169 = call fastcc double @archx_i64_div_to_f64(i64 %wa1, i64 %wb1)
  %abp170 = bitcast double %abp169 to i64
  %abp171 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %abp170, 1
  ret %ArchxAny %abp171
err.40:
  %abp172 = call fastcc %ArchxStr @archx_any_error_msg(i64 3, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp172)
  ret %ArchxAny zeroinitializer
op4:
  %abp173 = icmp uge i64 %ta, 1
  %abp174 = icmp ule i64 %ta, 3
  %abp175 = and i1 %abp173, %abp174
  %abp176 = icmp eq i64 %ta, 8
  %abp177 = or i1 %abp175, %abp176
  %abp178 = icmp uge i64 %tb, 1
  %abp179 = icmp ule i64 %tb, 3
  %abp180 = and i1 %abp178, %abp179
  %abp181 = icmp eq i64 %tb, 8
  %abp182 = or i1 %abp180, %abp181
  %abp183 = and i1 %abp177, %abp182
  br i1 %abp183, label %num.47, label %err.48
num.47:
  %abp184 = icmp eq i64 %ta, 3
  %abp185 = icmp eq i64 %tb, 3
  %abp186 = or i1 %abp184, %abp185
  br i1 %abp186, label %flt.49, label %int.50
flt.49:
  %abp187 = call fastcc double @archx_any_to_f64(%ArchxAny %a)
  %abp188 = call fastcc double @archx_any_to_f64(%ArchxAny %b)
  %abp189 = fcmp oeq double %abp188, 0.0
  br i1 %abp189, label %zero.51, label %ok.52
zero.51:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.divzero, i64 16)
  ret %ArchxAny zeroinitializer
ok.52:
  %abp190 = fdiv double %abp187, %abp188
  %abp191 = call double @llvm.floor.f64(double %abp190)
  %abp192 = bitcast double %abp191 to i64
  %abp193 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %abp192, 1
  ret %ArchxAny %abp193
int.50:
  %abp194 = icmp eq i64 %ta, 8
  %abp195 = icmp eq i64 %tb, 8
  %abp196 = or i1 %abp194, %abp195
  br i1 %abp196, label %big.53, label %small.54
big.53:
  %abp197 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)
  %abp198 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)
  %abp199 = insertvalue %ArchxBig { i64 0, ptr null }, i64 0, 0
  %abp200 = call fastcc i64 @archx_bigint_cmp(%ArchxBig %abp198, %ArchxBig %abp199)
  %abp201 = icmp eq i64 %abp200, 0
  br i1 %abp201, label %zero.55, label %ok.56
zero.55:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.divzero, i64 16)
  ret %ArchxAny zeroinitializer
ok.56:
  %abp202 = call fastcc %ArchxBig @archx_bigint_floordiv(%ArchxBig %abp197, %ArchxBig %abp198)
  %abp203 = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig %abp202)
  ret %ArchxAny %abp203
small.54:
  %abp204 = icmp eq i64 %wb1, 0
  br i1 %abp204, label %zero.57, label %ok.58
zero.57:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.divzero, i64 16)
  ret %ArchxAny zeroinitializer
ok.58:
  %abp205 = icmp eq i64 %wa1, -9223372036854775808
  %abp206 = icmp eq i64 %wb1, -1
  %abp207 = and i1 %abp205, %abp206
  br i1 %abp207, label %ovf.59, label %normal.60
ovf.59:
  call fastcc void @archx_any_fail_static(i64 4, ptr @.any.msg.overflow, i64 16)
  ret %ArchxAny zeroinitializer
normal.60:
  %abp208 = select i1 %abp207, i64 1, i64 %wb1
  %abp209 = sdiv i64 %wa1, %abp208
  %abp210 = srem i64 %wa1, %abp208
  %abp211 = icmp ne i64 %abp210, 0
  %abp212 = xor i64 %wa1, %abp208
  %abp213 = icmp slt i64 %abp212, 0
  %abp214 = and i1 %abp211, %abp213
  %abp215 = zext i1 %abp214 to i64
  %abp216 = sub i64 %abp209, %abp215
  %abp217 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %abp216, 1
  ret %ArchxAny %abp217
err.48:
  %abp218 = call fastcc %ArchxStr @archx_any_error_msg(i64 4, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp218)
  ret %ArchxAny zeroinitializer
op5:
  %abp219 = icmp uge i64 %ta, 1
  %abp220 = icmp ule i64 %ta, 3
  %abp221 = and i1 %abp219, %abp220
  %abp222 = icmp eq i64 %ta, 8
  %abp223 = or i1 %abp221, %abp222
  %abp224 = icmp uge i64 %tb, 1
  %abp225 = icmp ule i64 %tb, 3
  %abp226 = and i1 %abp224, %abp225
  %abp227 = icmp eq i64 %tb, 8
  %abp228 = or i1 %abp226, %abp227
  %abp229 = and i1 %abp223, %abp228
  br i1 %abp229, label %num.61, label %err.62
num.61:
  %abp230 = icmp eq i64 %ta, 3
  %abp231 = icmp eq i64 %tb, 3
  %abp232 = or i1 %abp230, %abp231
  br i1 %abp232, label %flt.63, label %int.64
flt.63:
  %abp233 = call fastcc double @archx_any_to_f64(%ArchxAny %a)
  %abp234 = call fastcc double @archx_any_to_f64(%ArchxAny %b)
  %abp235 = fcmp oeq double %abp234, 0.0
  br i1 %abp235, label %zero.65, label %ok.66
zero.65:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.divzero, i64 16)
  ret %ArchxAny zeroinitializer
ok.66:
  %abp236 = frem double %abp233, %abp234
  %abp237 = bitcast double %abp236 to i64
  %abp238 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %abp237, 1
  ret %ArchxAny %abp238
int.64:
  %abp239 = icmp eq i64 %ta, 8
  %abp240 = icmp eq i64 %tb, 8
  %abp241 = or i1 %abp239, %abp240
  br i1 %abp241, label %big.67, label %small.68
big.67:
  %abp242 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %a)
  %abp243 = call fastcc %ArchxBig @archx_any_to_big(%ArchxAny %b)
  %abp244 = insertvalue %ArchxBig { i64 0, ptr null }, i64 0, 0
  %abp245 = call fastcc i64 @archx_bigint_cmp(%ArchxBig %abp243, %ArchxBig %abp244)
  %abp246 = icmp eq i64 %abp245, 0
  br i1 %abp246, label %zero.69, label %ok.70
zero.69:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.divzero, i64 16)
  ret %ArchxAny zeroinitializer
ok.70:
  %abp247 = call fastcc %ArchxBig @archx_bigint_mod(%ArchxBig %abp242, %ArchxBig %abp243)
  %abp248 = call fastcc %ArchxAny @archx_any_from_big(%ArchxBig %abp247)
  ret %ArchxAny %abp248
small.68:
  %abp249 = icmp eq i64 %wb1, 0
  br i1 %abp249, label %zero.71, label %ok.72
zero.71:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.divzero, i64 16)
  ret %ArchxAny zeroinitializer
ok.72:
  %abp250 = icmp eq i64 %wa1, -9223372036854775808
  %abp251 = icmp eq i64 %wb1, -1
  %abp252 = and i1 %abp250, %abp251
  %abp253 = select i1 %abp252, i64 1, i64 %wb1
  %abp254 = srem i64 %wa1, %abp253
  %abp255 = icmp ne i64 %abp254, 0
  %abp256 = icmp slt i64 %abp254, 0
  %abp257 = icmp slt i64 %abp253, 0
  %abp258 = xor i1 %abp256, %abp257
  %abp259 = and i1 %abp255, %abp258
  %abp260 = select i1 %abp259, i64 %abp253, i64 0
  %abp261 = add i64 %abp254, %abp260
  %abp262 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %abp261, 1
  ret %ArchxAny %abp262
err.62:
  %abp263 = icmp eq i64 %ta, 4
  br i1 %abp263, label %strfmt_err.73, label %plain_err.74
strfmt_err.73:
  %abp264 = icmp eq i64 %tb, 5
  %abp265 = icmp eq i64 %tb, 6
  %abp266 = or i1 %abp264, %abp265
  br i1 %abp266, label %fmt_ret.75, label %fmt_bad.76
fmt_ret.75:
  %fsa0 = insertvalue %ArchxStr poison, i64 %wa1, 0
  %fsa1 = insertvalue %ArchxStr %fsa0, i64 %wa2, 1
  %abp267 = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %fsa1)
  %abp268 = extractvalue %ArchxStr %abp267, 0
  %abp269 = extractvalue %ArchxStr %abp267, 1
  %abp270 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %abp268, 1
  %abp271 = insertvalue %ArchxAny %abp270, i64 %abp269, 2
  ret %ArchxAny %abp271
fmt_bad.76:
  call fastcc void @archx_any_fail_static(i64 10, ptr @.any.msg.strfmt, i64 52)
  ret %ArchxAny zeroinitializer
plain_err.74:
  %abp272 = call fastcc %ArchxStr @archx_any_error_msg(i64 5, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp272)
  ret %ArchxAny zeroinitializer
op6:
  %abp273 = icmp uge i64 %ta, 1
  %abp274 = icmp ule i64 %ta, 3
  %abp275 = and i1 %abp273, %abp274
  %abp276 = icmp eq i64 %ta, 8
  %abp277 = or i1 %abp275, %abp276
  %abp278 = icmp uge i64 %tb, 1
  %abp279 = icmp ule i64 %tb, 3
  %abp280 = and i1 %abp278, %abp279
  %abp281 = icmp eq i64 %tb, 8
  %abp282 = or i1 %abp280, %abp281
  %abp283 = and i1 %abp277, %abp282
  br i1 %abp283, label %num.77, label %err.78
num.77:
  %abp284 = icmp eq i64 %ta, 3
  %abp285 = icmp eq i64 %tb, 3
  %abp286 = or i1 %abp284, %abp285
  br i1 %abp286, label %flt.79, label %int.80
flt.79:
  %abp287 = call fastcc double @archx_any_to_f64(%ArchxAny %a)
  %abp288 = call fastcc double @archx_any_to_f64(%ArchxAny %b)
  %abp289 = fcmp oeq double %abp287, 0.0
  %abp290 = fcmp olt double %abp288, 0.0
  %abp291 = and i1 %abp289, %abp290
  br i1 %abp291, label %zeroneg.81, label %fok.82
zeroneg.81:
  call fastcc void @archx_any_fail_static(i64 3, ptr @.any.msg.zeronegpow, i64 24)
  ret %ArchxAny zeroinitializer
fok.82:
  %abp292 = call double @pow(double %abp287, double %abp288)
  %abp293 = bitcast double %abp292 to i64
  %abp294 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %abp293, 1
  ret %ArchxAny %abp294
int.80:
  %abp295 = icmp eq i64 %tb, 8
  br i1 %abp295, label %expbig.83, label %expsmall.84
expsmall.84:
  %abp296 = icmp slt i64 %wb1, 0
  br i1 %abp296, label %negexp.85, label %posexp.86
negexp.85:
  call fastcc void @archx_any_fail_static(i64 9, ptr @.any.msg.negexp, i64 60)
  ret %ArchxAny zeroinitializer
posexp.86:
  %abp297 = call fastcc i64 @archx_any_ipow_checked(i64 %wa1, i64 %wb1)
  %abp298 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %abp297, 1
  ret %ArchxAny %abp298
expbig.83:
  ret %ArchxAny zeroinitializer
err.78:
  %abp299 = call fastcc %ArchxStr @archx_any_error_msg(i64 6, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp299)
  ret %ArchxAny zeroinitializer
op7:
  %abp300 = icmp eq i64 %ta, 7
  %abp301 = icmp eq i64 %tb, 7
  %abp302 = and i1 %abp300, %abp301
  br i1 %abp302, label %set.87, label %not_set.88
set.87:
  %abp303 = call fastcc %ArchxAny @archx_any_set_op(%ArchxAny %a, %ArchxAny %b, i64 1, ptr %reg)
  ret %ArchxAny %abp303
not_set.88:
  %abp304 = icmp eq i64 %ta, 1
  %abp305 = icmp eq i64 %ta, 2
  %abp306 = or i1 %abp304, %abp305
  %abp307 = icmp eq i64 %tb, 1
  %abp308 = icmp eq i64 %tb, 2
  %abp309 = or i1 %abp307, %abp308
  %abp310 = and i1 %abp306, %abp309
  br i1 %abp310, label %int.89, label %not_int.90
int.89:
  %abp311 = and i64 %wa1, %wb1
  %abp312 = and i1 %abp304, %abp307
  %abp313 = select i1 %abp312, i64 1, i64 2
  %abp314 = insertvalue %ArchxAny { i64 0, i64 0, i64 0 }, i64 %abp313, 0
  %abp315 = insertvalue %ArchxAny %abp314, i64 %abp311, 1
  ret %ArchxAny %abp315
not_int.90:
  %abp316 = icmp eq i64 %ta, 8
  %abp317 = icmp eq i64 %tb, 8
  %abp318 = or i1 %abp316, %abp317
  br i1 %abp318, label %biger.91, label %plain.92
biger.91:
  call fastcc void @archx_any_fail_static(i64 10, ptr @.any.msg.bigbitwise, i64 49)
  ret %ArchxAny zeroinitializer
plain.92:
  %abp319 = call fastcc %ArchxStr @archx_any_error_msg(i64 7, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp319)
  ret %ArchxAny zeroinitializer
op8:
  %abp320 = icmp eq i64 %ta, 7
  %abp321 = icmp eq i64 %tb, 7
  %abp322 = and i1 %abp320, %abp321
  br i1 %abp322, label %set.93, label %not_set.94
set.93:
  %abp323 = call fastcc %ArchxAny @archx_any_set_op(%ArchxAny %a, %ArchxAny %b, i64 2, ptr %reg)
  ret %ArchxAny %abp323
not_set.94:
  %abp324 = icmp eq i64 %ta, 1
  %abp325 = icmp eq i64 %ta, 2
  %abp326 = or i1 %abp324, %abp325
  %abp327 = icmp eq i64 %tb, 1
  %abp328 = icmp eq i64 %tb, 2
  %abp329 = or i1 %abp327, %abp328
  %abp330 = and i1 %abp326, %abp329
  br i1 %abp330, label %int.95, label %not_int.96
int.95:
  %abp331 = or i64 %wa1, %wb1
  %abp332 = and i1 %abp324, %abp327
  %abp333 = select i1 %abp332, i64 1, i64 2
  %abp334 = insertvalue %ArchxAny { i64 0, i64 0, i64 0 }, i64 %abp333, 0
  %abp335 = insertvalue %ArchxAny %abp334, i64 %abp331, 1
  ret %ArchxAny %abp335
not_int.96:
  %abp336 = icmp eq i64 %ta, 8
  %abp337 = icmp eq i64 %tb, 8
  %abp338 = or i1 %abp336, %abp337
  br i1 %abp338, label %biger.97, label %plain.98
biger.97:
  call fastcc void @archx_any_fail_static(i64 10, ptr @.any.msg.bigbitwise, i64 49)
  ret %ArchxAny zeroinitializer
plain.98:
  %abp339 = call fastcc %ArchxStr @archx_any_error_msg(i64 8, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp339)
  ret %ArchxAny zeroinitializer
op9:
  %abp340 = icmp eq i64 %ta, 7
  %abp341 = icmp eq i64 %tb, 7
  %abp342 = and i1 %abp340, %abp341
  br i1 %abp342, label %set.99, label %not_set.100
set.99:
  %abp343 = call fastcc %ArchxAny @archx_any_set_op(%ArchxAny %a, %ArchxAny %b, i64 3, ptr %reg)
  ret %ArchxAny %abp343
not_set.100:
  %abp344 = icmp eq i64 %ta, 1
  %abp345 = icmp eq i64 %ta, 2
  %abp346 = or i1 %abp344, %abp345
  %abp347 = icmp eq i64 %tb, 1
  %abp348 = icmp eq i64 %tb, 2
  %abp349 = or i1 %abp347, %abp348
  %abp350 = and i1 %abp346, %abp349
  br i1 %abp350, label %int.101, label %not_int.102
int.101:
  %abp351 = xor i64 %wa1, %wb1
  %abp352 = and i1 %abp344, %abp347
  %abp353 = select i1 %abp352, i64 1, i64 2
  %abp354 = insertvalue %ArchxAny { i64 0, i64 0, i64 0 }, i64 %abp353, 0
  %abp355 = insertvalue %ArchxAny %abp354, i64 %abp351, 1
  ret %ArchxAny %abp355
not_int.102:
  %abp356 = icmp eq i64 %ta, 8
  %abp357 = icmp eq i64 %tb, 8
  %abp358 = or i1 %abp356, %abp357
  br i1 %abp358, label %biger.103, label %plain.104
biger.103:
  call fastcc void @archx_any_fail_static(i64 10, ptr @.any.msg.bigbitwise, i64 49)
  ret %ArchxAny zeroinitializer
plain.104:
  %abp359 = call fastcc %ArchxStr @archx_any_error_msg(i64 9, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp359)
  ret %ArchxAny zeroinitializer
op10:
  %abp360 = icmp eq i64 %ta, 1
  %abp361 = icmp eq i64 %ta, 2
  %abp362 = icmp eq i64 %ta, 8
  %abp363 = or i1 %abp360, %abp361
  %abp364 = or i1 %abp363, %abp362
  %abp365 = icmp eq i64 %tb, 1
  %abp366 = icmp eq i64 %tb, 2
  %abp367 = icmp eq i64 %tb, 8
  %abp368 = or i1 %abp365, %abp366
  %abp369 = or i1 %abp368, %abp367
  %abp370 = and i1 %abp364, %abp369
  br i1 %abp370, label %int.105, label %err.106
int.105:
  %abp372 = icmp eq i64 %tb, 8
  br i1 %abp372, label %b_big.107, label %b_small.108
b_big.107:
  br label %neg.110
b_small.108:
  %abp373 = icmp slt i64 %wb1, 0
  br i1 %abp373, label %neg.110, label %store.111
store.111:
  store i64 %wb1, ptr %abp371_a371, align 8
  br label %ok.109
neg.110:
  call fastcc void @archx_any_fail_static(i64 9, ptr @.any.msg.negshift, i64 20)
  ret %ArchxAny zeroinitializer
ok.109:
  %abp374 = load i64, ptr %abp371_a371, align 8
  %abp375 = and i64 %abp374, 63
  %abp376 = shl i64 %wa1, %abp375
  %abp377 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %abp376, 1
  ret %ArchxAny %abp377
err.106:
  %abp378 = call fastcc %ArchxStr @archx_any_error_msg(i64 10, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp378)
  ret %ArchxAny zeroinitializer
op11:
  %abp379 = icmp eq i64 %ta, 1
  %abp380 = icmp eq i64 %ta, 2
  %abp381 = icmp eq i64 %ta, 8
  %abp382 = or i1 %abp379, %abp380
  %abp383 = or i1 %abp382, %abp381
  %abp384 = icmp eq i64 %tb, 1
  %abp385 = icmp eq i64 %tb, 2
  %abp386 = icmp eq i64 %tb, 8
  %abp387 = or i1 %abp384, %abp385
  %abp388 = or i1 %abp387, %abp386
  %abp389 = and i1 %abp383, %abp388
  br i1 %abp389, label %int.112, label %err.113
int.112:
  %abp391 = icmp eq i64 %tb, 8
  br i1 %abp391, label %b_big.114, label %b_small.115
b_big.114:
  br label %neg.117
b_small.115:
  %abp392 = icmp slt i64 %wb1, 0
  br i1 %abp392, label %neg.117, label %store.118
store.118:
  store i64 %wb1, ptr %abp390_a390, align 8
  br label %ok.116
neg.117:
  call fastcc void @archx_any_fail_static(i64 9, ptr @.any.msg.negshift, i64 20)
  ret %ArchxAny zeroinitializer
ok.116:
  %abp393 = load i64, ptr %abp390_a390, align 8
  %abp394 = and i64 %abp393, 63
  %abp395 = ashr i64 %wa1, %abp394
  %abp396 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %abp395, 1
  ret %ArchxAny %abp396
err.113:
  %abp397 = call fastcc %ArchxStr @archx_any_error_msg(i64 11, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp397)
  ret %ArchxAny zeroinitializer
op_bad:
  %abp398 = call fastcc %ArchxStr @archx_any_error_msg(i64 0, %ArchxAny %a, %ArchxAny %b)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %abp398)
  ret %ArchxAny zeroinitializer
}

define private fastcc %ArchxAny @archx_any_get_idx(%ArchxAny %target, %ArchxAny %idx) {
entry:
  %ttag = extractvalue %ArchxAny %target, 0
  %tw1 = extractvalue %ArchxAny %target, 1
  %tw2 = extractvalue %ArchxAny %target, 2
  %itag = extractvalue %ArchxAny %idx, 0
  %iw1 = extractvalue %ArchxAny %idx, 1
  %agi1 = icmp eq i64 %ttag, 5
  %agi2 = icmp eq i64 %ttag, 10
  %agi3 = or i1 %agi1, %agi2
  br i1 %agi3, label %list.1, label %chk_dict.2
list.1:
  %agi4 = icmp uge i64 %itag, 1
  %agi5 = icmp ule i64 %itag, 2
  %agi6 = and i1 %agi4, %agi5
  br i1 %agi6, label %gl_idx.3, label %gl_badty.4
gl_badty.4:
  %agi7 = call fastcc %ArchxStr @archx_any_error_msg(i64 31, %ArchxAny %target, %ArchxAny %idx)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %agi7)
  ret %ArchxAny zeroinitializer
gl_idx.3:
  %lraw = and i64 %tw1, -4
  %lp = inttoptr i64 %lraw to ptr
  %lvec = load %ArchxVec, ptr %lp, align 8
  %llen = extractvalue %ArchxVec %lvec, 0
  %agi8 = icmp slt i64 %iw1, 0
  %agi9 = add i64 %iw1, %llen
  %agi10 = select i1 %agi8, i64 %agi9, i64 %iw1
  %agi11 = icmp uge i64 %agi10, %llen
  br i1 %agi11, label %gl_oob.5, label %gl_ok.6
gl_oob.5:
  call fastcc void @archx_any_fail_static(i64 7, ptr @.any.msg.listindex, i64 23)
  ret %ArchxAny zeroinitializer
gl_ok.6:
  %ldat = extractvalue %ArchxVec %lvec, 2
  %agi12 = getelementptr inbounds %ArchxAny, ptr %ldat, i64 %agi10
  %agi13 = load %ArchxAny, ptr %agi12, align 8
  %agi14 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %agi13)
  ret %ArchxAny %agi14
chk_dict.2:
  %agi15 = icmp eq i64 %ttag, 6
  br i1 %agi15, label %g_dict.7, label %chk_str.8
g_dict.7:
  %agi16 = call fastcc i64 @archx_dict_lookup_any(i64 %tw1, %ArchxAny %idx)
  %agi17 = icmp sge i64 %agi16, 0
  br i1 %agi17, label %gd_ok.9, label %gd_miss.10
gd_miss.10:
  call fastcc void @archx_any_fail_static(i64 8, ptr @.any.msg.missingkey, i64 13)
  ret %ArchxAny zeroinitializer
gd_ok.9:
  %draw = and i64 %tw1, -4
  %dh = inttoptr i64 %draw to ptr
  %dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6
  %dvals = load ptr, ptr %dvp, align 8
  %agi18 = getelementptr inbounds %ArchxAny, ptr %dvals, i64 %agi16
  %agi19 = load %ArchxAny, ptr %agi18, align 8
  %agi20 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %agi19)
  ret %ArchxAny %agi20
chk_str.8:
  %agi21 = icmp eq i64 %ttag, 4
  br i1 %agi21, label %str_chk.11, label %bad_target.12
str_chk.11:
  %agi22 = icmp uge i64 %itag, 1
  %agi23 = icmp ule i64 %itag, 2
  %agi24 = and i1 %agi22, %agi23
  br i1 %agi24, label %g_str.13, label %str_badty.14
str_badty.14:
  %agi25 = call fastcc %ArchxStr @archx_any_error_msg(i64 32, %ArchxAny %target, %ArchxAny %idx)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %agi25)
  ret %ArchxAny zeroinitializer
g_str.13:
  %slen = and i64 %tw1, 4294967295
  %agi26 = icmp slt i64 %iw1, 0
  %agi27 = add i64 %iw1, %slen
  %agi28 = select i1 %agi26, i64 %agi27, i64 %iw1
  %agi29 = icmp uge i64 %agi28, %slen
  br i1 %agi29, label %gs_oob.15, label %gs_ok.16
gs_oob.15:
  call fastcc void @archx_any_fail_static(i64 7, ptr @.any.msg.strindex, i64 25)
  ret %ArchxAny zeroinitializer
gs_ok.16:
  %ss0 = insertvalue %ArchxStr poison, i64 %tw1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %tw2, 1
  %agi30 = call fastcc %ArchxStr @archx_str_byte_at(%ArchxStr %ss1, i64 %agi28)
  %agi31 = extractvalue %ArchxStr %agi30, 0
  %agi32 = extractvalue %ArchxStr %agi30, 1
  %agi33 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %agi31, 1
  %agi34 = insertvalue %ArchxAny %agi33, i64 %agi32, 2
  ret %ArchxAny %agi34
bad_target.12:
  %agi35 = call fastcc %ArchxStr @archx_any_error_msg(i64 30, %ArchxAny %target, %ArchxAny %idx)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %agi35)
  ret %ArchxAny zeroinitializer
}

define private fastcc %ArchxStr @archx_any_type_name(%ArchxAny %v) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %atn1 = icmp eq i64 %tag, 0
    br i1 %atn1, label %none.9, label %chk.1
none.9:
  %atn2 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.none, i64 8, ptr null)
    ret %ArchxStr %atn2
chk.1:
  %atn3 = icmp eq i64 %tag, 1
    br i1 %atn3, label %bool.10, label %chk.2
bool.10:
  %atn4 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.bool, i64 4, ptr null)
    ret %ArchxStr %atn4
chk.2:
  %atn5 = icmp eq i64 %tag, 2
    br i1 %atn5, label %int.11, label %chk.3
int.11:
  %atn6 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.int, i64 3, ptr null)
    ret %ArchxStr %atn6
chk.3:
  %atn7 = icmp eq i64 %tag, 3
    br i1 %atn7, label %float.12, label %chk.4
float.12:
  %atn8 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.float, i64 5, ptr null)
    ret %ArchxStr %atn8
chk.4:
  %atn9 = icmp eq i64 %tag, 4
    br i1 %atn9, label %str.13, label %chk.5
str.13:
  %atn10 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.str, i64 3, ptr null)
    ret %ArchxStr %atn10
chk.5:
  %atn11 = icmp eq i64 %tag, 5
    br i1 %atn11, label %list.14, label %chk.6
list.14:
  %atn12 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.list, i64 4, ptr null)
    ret %ArchxStr %atn12
chk.6:
  %atn13 = icmp eq i64 %tag, 6
    br i1 %atn13, label %dict.15, label %chk.7
dict.15:
  %atn14 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.dict, i64 4, ptr null)
    ret %ArchxStr %atn14
chk.7:
  %atn15 = icmp eq i64 %tag, 7
    br i1 %atn15, label %set.16, label %chk_hi.8
set.16:
  %atn16 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.set, i64 3, ptr null)
    ret %ArchxStr %atn16
chk_hi.8:
  %atn17 = icmp eq i64 %tag, 8
    br i1 %atn17, label %int8.17, label %c9.18
int8.17:
  %atn18 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.int, i64 3, ptr null)
    ret %ArchxStr %atn18
c9.18:
  %atn19 = icmp eq i64 %tag, 9
    br i1 %atn19, label %function.19, label %c10.20
function.19:
  %atn20 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.function, i64 8, ptr null)
    ret %ArchxStr %atn20
c10.20:
  %atn21 = icmp eq i64 %tag, 10
    br i1 %atn21, label %tuple.21, label %c11.22
tuple.21:
  %atn22 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.tuple, i64 5, ptr null)
    ret %ArchxStr %atn22
c11.22:
  %atn23 = icmp eq i64 %tag, 11
    br i1 %atn23, label %user.23, label %other.26
user.23:
  %atn24 = extractvalue %ArchxAny %v, 2
  %atn25 = call fastcc %ArchxStr @archx_any_user_type_name(i64 %atn24)
    ret %ArchxStr %atn25
other.26:
  %atn26 = icmp eq i64 %tag, 12
    br i1 %atn26, label %boxed.24, label %final.25
boxed.24:
  %atn27 = extractvalue %ArchxAny %v, 2
  %atn28 = inttoptr i64 %atn27 to ptr
  %atn29 = getelementptr inbounds { ptr, ptr, i64, i64, i64 }, ptr %atn28, i32 0, i32 1
  %atn30 = load ptr, ptr %atn29, align 8
  %atn31 = getelementptr inbounds { ptr, ptr, i64, i64, i64 }, ptr %atn28, i32 0, i32 2
  %atn32 = load i64, ptr %atn31, align 8
  %atn33 = call fastcc %ArchxStr @archx_str_from_slice(ptr %atn30, i64 %atn32, ptr null)
    ret %ArchxStr %atn33
final.25:
  %atn34 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.set, i64 3, ptr null)
    ret %ArchxStr %atn34
}

@.any.uname.default = private unnamed_addr constant [7 x i8] c"object\00", align 1
define private fastcc %ArchxStr @archx_any_user_type_name(i64 %tid) {
entry:
  %d = call fastcc %ArchxStr @archx_str_from_slice(ptr @.any.uname.default, i64 6, ptr null)
  ret %ArchxStr %d
}

@.tn.none = private unnamed_addr constant [9 x i8] c"NoneType\00", align 1
@.tn.bool = private unnamed_addr constant [5 x i8] c"bool\00", align 1
@.tn.int = private unnamed_addr constant [4 x i8] c"int\00", align 1
@.tn.float = private unnamed_addr constant [6 x i8] c"float\00", align 1
@.tn.str = private unnamed_addr constant [4 x i8] c"str\00", align 1
@.tn.list = private unnamed_addr constant [5 x i8] c"list\00", align 1
@.tn.dict = private unnamed_addr constant [5 x i8] c"dict\00", align 1
@.tn.set = private unnamed_addr constant [4 x i8] c"set\00", align 1
@.tn.tuple = private unnamed_addr constant [6 x i8] c"tuple\00", align 1
@.tn.function = private unnamed_addr constant [9 x i8] c"function\00", align 1
@.fn.repr = private unnamed_addr constant [11 x i8] c"<function>\00", align 1

define private fastcc void @archx_any_drop(%ArchxAny %v) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %pod = icmp ult i64 %tag, 4
  br i1 %pod, label %done, label %heap_chk
heap_chk:
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is_str = icmp eq i64 %tag, 4
  br i1 %is_str, label %d_str, label %chk_list
d_str:
  %s0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %s1 = insertvalue %ArchxStr %s0, i64 %w2, 1
  call fastcc void @archx_str_drop(%ArchxStr %s1)
  ret void
chk_list:
  %is_list5 = icmp eq i64 %tag, 5
  %is_list10 = icmp eq i64 %tag, 10
  %is_list = or i1 %is_list5, %is_list10
  br i1 %is_list, label %d_list, label %chk_dict
d_list:
  %lp_raw = and i64 %w1, -4
  %lp_z = icmp eq i64 %lp_raw, 0
  br i1 %lp_z, label %done, label %d_list_do
d_list_do:
  %lp = inttoptr i64 %lp_raw to ptr
  %vec = load %ArchxVec, ptr %lp, align 8
  call fastcc void @archx_vec_drop_y(%ArchxVec %vec)
  %ltag = and i64 %w1, 3
  %lheap = icmp eq i64 %ltag, 1
  br i1 %lheap, label %d_list_free, label %done
d_list_free:
  call void @free(ptr %lp)
  ret void
chk_dict:
  %is_dict = icmp eq i64 %tag, 6
  br i1 %is_dict, label %d_dict, label %chk_set
d_dict:
  call fastcc void @archx_dict_drop_y_y(i64 %w1)
  ret void
chk_set:
  %is_set = icmp eq i64 %tag, 7
  br i1 %is_set, label %d_set, label %chk_big
d_set:
  call fastcc void @archx_set_drop_y(i64 %w1)
  br label %done
chk_big:
  ; AX-027: tag 8 boxes a big int as { small, heap } — free the heap buffer if present.
  %is_big = icmp eq i64 %tag, 8
  br i1 %is_big, label %d_big, label %chk_fn
d_big:
  %bp = inttoptr i64 %w2 to ptr
  %bz = icmp eq ptr %bp, null
  br i1 %bz, label %done, label %d_big_do
d_big_do:
  call void @free(ptr %bp)
  ret void
chk_fn:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %d_fn, label %chk_gen
d_fn:
  %fenv = inttoptr i64 %w1 to ptr
  call fastcc void @archx_fn_drop(ptr %fenv)
  ret void
chk_gen:
  br label %chk_user
chk_user:
  br label %done
done:
  ret void
}

define private fastcc %ArchxAny @archx_any_clone(%ArchxAny %v) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %pod = icmp ult i64 %tag, 4
  br i1 %pod, label %ret_self, label %heap_chk
ret_self:
  ret %ArchxAny %v
heap_chk:
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is_str = icmp eq i64 %tag, 4
  br i1 %is_str, label %c_str, label %chk_list
c_str:
  %s0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %s1 = insertvalue %ArchxStr %s0, i64 %w2, 1
  %sc = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %s1)
  %sw0 = extractvalue %ArchxStr %sc, 0
  %sw1 = extractvalue %ArchxStr %sc, 1
  %as0 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %sw0, 1
  %as1 = insertvalue %ArchxAny %as0, i64 %sw1, 2
  ret %ArchxAny %as1
chk_list:
  %is_list5 = icmp eq i64 %tag, 5
  %is_list10 = icmp eq i64 %tag, 10
  %is_list = or i1 %is_list5, %is_list10
  br i1 %is_list, label %c_list, label %chk_dict
c_list:
  %lp_raw = and i64 %w1, -4
  %lp = inttoptr i64 %lp_raw to ptr
  %vec = load %ArchxVec, ptr %lp, align 8
  %vc = call fastcc %ArchxVec @archx_vec_clone_y(%ArchxVec %vec)
  %ncell = call noalias align 16 ptr @malloc(i64 24)
  %nc_null = icmp eq ptr %ncell, null
  br i1 %nc_null, label %oom, label %c_list_ok
oom:
  call void @archx_oom_fail()
  unreachable
c_list_ok:
  store %ArchxVec %vc, ptr %ncell, align 8
  %nci = ptrtoint ptr %ncell to i64
  %nct = or i64 %nci, 1
  %alz = insertvalue %ArchxAny zeroinitializer, i64 %tag, 0
  %al0 = insertvalue %ArchxAny %alz, i64 %nct, 1
  ret %ArchxAny %al0
chk_dict:
  %is_dict = icmp eq i64 %tag, 6
  br i1 %is_dict, label %c_dict, label %chk_setb
c_dict:
  %dc = call fastcc i64 @archx_dict_clone_y_y(i64 %w1)
  %ad0 = insertvalue %ArchxAny { i64 6, i64 0, i64 0 }, i64 %dc, 1
  ret %ArchxAny %ad0
chk_setb:
  %is_setb = icmp eq i64 %tag, 7
  br i1 %is_setb, label %c_set, label %chk_big
c_set:
  %ec = call fastcc i64 @archx_set_clone_y(i64 %w1)
  %ae0 = insertvalue %ArchxAny { i64 7, i64 0, i64 0 }, i64 %ec, 1
  ret %ArchxAny %ae0
chk_big:
  ; AX-027: tag 8 (big int) — a small form (heap == null) clones as itself; otherwise copy limbs.
  %is_big = icmp eq i64 %tag, 8
  br i1 %is_big, label %c_big, label %chk_fn
chk_fn:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %c_fn, label %chk_gen
c_fn:
  %fenv = inttoptr i64 %w1 to ptr
  %fclone = call fastcc ptr @archx_fn_clone(ptr %fenv)
  ret %ArchxAny %v
chk_gen:
  br label %chk_user
chk_user:
  br label %c_self
c_self:
  ret %ArchxAny %v
c_big:
  %bp = inttoptr i64 %w2 to ptr
  %bz = icmp eq ptr %bp, null
  br i1 %bz, label %c_self, label %c_big_do
c_big_do:
  %bln = load i64, ptr %bp, align 8
  %blneg = icmp slt i64 %bln, 0
  %blabs0 = sub i64 0, %bln
  %blabs = select i1 %blneg, i64 %blabs0, i64 %bln
  %bbytes = mul i64 %blabs, 8
  %bsz = add i64 %bbytes, 8
  %nb = call noalias ptr @malloc(i64 %bsz)
  %nbz = icmp eq ptr %nb, null
  br i1 %nbz, label %boom, label %bcopy
boom:
  call void @archx_oom_fail()
  unreachable
bcopy:
  %nbb = getelementptr i8, ptr %nb, i64 8
  %pbb = getelementptr i8, ptr %bp, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr %nbb, ptr %pbb, i64 %bbytes, i1 false)
  store i64 %bln, ptr %nb, align 8
  %nbi = ptrtoint ptr %nb to i64
  %ab0 = insertvalue %ArchxAny { i64 8, i64 0, i64 0 }, i64 %w1, 1
  %ab1 = insertvalue %ArchxAny %ab0, i64 %nbi, 2
  ret %ArchxAny %ab1
}

define private fastcc i64 @archx_any_hash(%ArchxAny %v) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %h_none, label %chk_int
h_none:
  ret i64 5871781006564002453
chk_int:
  %le2 = icmp ule i64 %tag, 2
  br i1 %le2, label %h_i64, label %chk_flt
h_i64:
  %hi = call fastcc i64 @archx_hash_i64(i64 %w1)
  ret i64 %hi
chk_flt:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %h_flt, label %chk_str
h_flt:
  %fv = bitcast i64 %w1 to double
  %iv = call i64 @llvm.fptosi.sat.i64.f64(double %fv)
  %back = sitofp i64 %iv to double
  %exact = fcmp oeq double %fv, %back
  %hkey = select i1 %exact, i64 %iv, i64 %w1
  %hf = call fastcc i64 @archx_hash_i64(i64 %hkey)
  ret i64 %hf
chk_str:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %h_str, label %chk_big
h_str:
  %w2 = extractvalue %ArchxAny %v, 2
  %s0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %s1 = insertvalue %ArchxStr %s0, i64 %w2, 1
  %hs = call fastcc i64 @archx_hash_str(%ArchxStr %s1)
  ret i64 %hs
chk_big:
  ; AX-027: a big int that fits one limb hashes exactly like the equal `int` (tag 2), so
  ; `d[2**40]` and `d[1099511627776]` collide correctly; larger values fold limbs.
  %is_big = icmp eq i64 %tag, 8
  br i1 %is_big, label %h_big, label %chk_fn
h_big:
  %bw2 = extractvalue %ArchxAny %v, 2
  %bhp = inttoptr i64 %bw2 to ptr
  %bhz = icmp eq ptr %bhp, null
  br i1 %bhz, label %h_big_small, label %h_big_heap
h_big_small:
  %hsm = call fastcc i64 @archx_hash_i64(i64 %w1)
  ret i64 %hsm
h_big_heap:
  %bl = load i64, ptr %bhp, align 8
  %blneg = icmp slt i64 %bl, 0
  %bl0 = sub i64 0, %bl
  %blen = select i1 %blneg, i64 %bl0, i64 %bl
  %is1 = icmp eq i64 %blen, 1
  br i1 %is1, label %h_big_one, label %h_big_many
h_big_one:
  %l1p = getelementptr i64, ptr %bhp, i64 1
  %l1 = load i64, ptr %l1p, align 8
  %l1n = sub i64 0, %l1
  %l1s = select i1 %blneg, i64 %l1n, i64 %l1
  %h1 = call fastcc i64 @archx_hash_i64(i64 %l1s)
  ret i64 %h1
h_big_many:
  %hbi = alloca i64, align 8
  %h = alloca i64, align 8
  store i64 %blen, ptr %hbi, align 8
  store i64 %blen, ptr %h, align 8
  br label %h_big_loop
h_big_loop:
  %hbiv = load i64, ptr %hbi, align 8
  %more = icmp sgt i64 %hbiv, 0
  br i1 %more, label %h_big_body, label %h_big_fin
h_big_body:
  %lp = getelementptr i64, ptr %bhp, i64 %hbiv
  %lv = load i64, ptr %lp, align 8
  %hv = load i64, ptr %h, align 8
  %hm = mul i64 %hv, 1000003
  %hx = xor i64 %hm, %lv
  store i64 %hx, ptr %h, align 8
  %inext = sub i64 %hbiv, 1
  store i64 %inext, ptr %hbi, align 8
  br label %h_big_loop
h_big_fin:
  %hbf = load i64, ptr %h, align 8
  %hbfn = sub i64 0, %hbf
  %hbfs = select i1 %blneg, i64 %hbfn, i64 %hbf
  %h2 = call fastcc i64 @archx_hash_i64(i64 %hbfs)
  ret i64 %h2
chk_fn:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %h_fn, label %unhash
h_fn:
  %hfh = call fastcc i64 @archx_hash_i64(i64 %w1)
  ret i64 %hfh
unhash:
  %um = call fastcc %ArchxStr @archx_any_error_msg(i64 36, %ArchxAny %v, %ArchxAny %v)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %um)
  ret i64 0
}

define private fastcc %ArchxStr @archx_any_to_str(%ArchxAny %v, ptr %reg) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %s_none, label %c1
s_none:
  %rn = call fastcc %ArchxStr @archx_str_from_slice(ptr @.str.none, i64 4, ptr %reg)
  ret %ArchxStr %rn
c1:
  %is1 = icmp eq i64 %tag, 1
  br i1 %is1, label %s_bool, label %c2
s_bool:
  %bt = icmp ne i64 %w1, 0
  %bp = select i1 %bt, ptr @.str.true, ptr @.str.false
  %bl = select i1 %bt, i64 4, i64 5
  %rb = call fastcc %ArchxStr @archx_str_from_slice(ptr %bp, i64 %bl, ptr %reg)
  ret %ArchxStr %rb
c2:
  %is2 = icmp eq i64 %tag, 2
  br i1 %is2, label %s_int, label %c3
s_int:
  %ri = call fastcc %ArchxStr @archx_str_from_int(i64 %w1, ptr %reg)
  ret %ArchxStr %ri
c3:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %s_flt, label %c4
s_flt:
  %fv = bitcast i64 %w1 to double
  %rf = call fastcc %ArchxStr @archx_str_from_float(double %fv, ptr %reg)
  ret %ArchxStr %rf
c4:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %s_str, label %c8
c8:
  %is8 = icmp eq i64 %tag, 8
  br i1 %is8, label %s_big, label %s_other
s_big:
  %bpbig = inttoptr i64 %w2 to ptr
  %bb0 = insertvalue %ArchxBig poison, i64 %w1, 0
  %bb1 = insertvalue %ArchxBig %bb0, ptr %bpbig, 1
  %bs = call fastcc %ArchxStr @archx_bigint_to_str(%ArchxBig %bb1, ptr %reg)
  ret %ArchxStr %bs
s_str:
  %ss0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %w2, 1
  %rc = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %ss1)
  ret %ArchxStr %rc
s_other:
  %rt = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %v)
  ret %ArchxStr %rt
}
@.any.setempty = private unnamed_addr constant [6 x i8] c"set()\00", align 1

define private fastcc void @archx_any_print(%ArchxAny %v, i1 %newline, i1 %container) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %w2 = extractvalue %ArchxAny %v, 2
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %p_none, label %c1
p_none:
  %cn = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr @.str.none)
  br label %finish_nl
c1:
  %is1 = icmp eq i64 %tag, 1
  br i1 %is1, label %p_bool, label %c2
p_bool:
  %bt = icmp ne i64 %w1, 0
  %bp = select i1 %bt, ptr @.str.true, ptr @.str.false
  %cb = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr %bp)
  br label %finish_nl
c2:
  %is2 = icmp eq i64 %tag, 2
  br i1 %is2, label %p_int, label %c3
p_int:
  %ci = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %w1)
  br label %finish_nl
c3:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %p_flt, label %c4
p_flt:
  %fv = bitcast i64 %w1 to double
  call fastcc void @archx_print_float(double %fv, i1 false)
  br label %finish_nl
c4:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %p_str, label %c5
p_str:
  %ss0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %w2, 1
  call fastcc void @archx_str_print(%ArchxStr %ss1, i1 false)
  br label %finish_nl
c5:
  %is5 = icmp eq i64 %tag, 5
  br i1 %is5, label %p_list, label %c5b
c5b:
  %is10 = icmp eq i64 %tag, 10
  br i1 %is10, label %p_tuple, label %c8
c8:
  %is8 = icmp eq i64 %tag, 8
  br i1 %is8, label %p_big, label %p_fnchk
p_big:
  %bp8 = inttoptr i64 %w2 to ptr
  %pb0 = insertvalue %ArchxBig poison, i64 %w1, 0
  %pb1 = insertvalue %ArchxBig %pb0, ptr %bp8, 1
  %pbs = call fastcc %ArchxStr @archx_bigint_to_str(%ArchxBig %pb1, ptr null)
  call fastcc void @archx_str_print(%ArchxStr %pbs, i1 false)
  call fastcc void @archx_str_drop(%ArchxStr %pbs)
  br label %finish_nl
p_tuple:
  %to = call i32 @putchar(i32 40)
  %traw = and i64 %w1, -4
  %tp = inttoptr i64 %traw to ptr
  %tvec = load %ArchxVec, ptr %tp, align 8
  %tlen = extractvalue %ArchxVec %tvec, 0
  %tdat = extractvalue %ArchxVec %tvec, 2
  br label %tt_cond
tt_cond:
  %ti = phi i64 [ 0, %p_tuple ], [ %ti_next, %tt_elem ]
  %tmore = icmp slt i64 %ti, %tlen
  br i1 %tmore, label %tt_body, label %tt_done
tt_body:
  %tgt0 = icmp sgt i64 %ti, 0
  br i1 %tgt0, label %tt_sep, label %tt_elem
tt_sep:
  %tsc = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %tt_elem
tt_elem:
  %tep = getelementptr inbounds %ArchxAny, ptr %tdat, i64 %ti
  %te = load %ArchxAny, ptr %tep, align 8
  call fastcc void @archx_any_print(%ArchxAny %te, i1 false, i1 true)
  %ti_next = add nuw nsw i64 %ti, 1 ; archx.proof kind=loop-bound value=%ti_next site=runtime detail=tuple print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %tt_cond
tt_done:
  %tone = icmp eq i64 %tlen, 1
  br i1 %tone, label %tt_comma, label %tt_close
tt_comma:
  %tcm = call i32 @putchar(i32 44)
  br label %tt_close
tt_close:
  %tc = call i32 @putchar(i32 41)
  br label %finish_nl
p_list:
  %lo = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)
  %lraw = and i64 %w1, -4
  %lp = inttoptr i64 %lraw to ptr
  %lvec = load %ArchxVec, ptr %lp, align 8
  %llen = extractvalue %ArchxVec %lvec, 0
  %ldat = extractvalue %ArchxVec %lvec, 2
  br label %ll_cond
ll_cond:
  %li = phi i64 [ 0, %p_list ], [ %li_next, %ll_elem ]
  %lmore = icmp slt i64 %li, %llen
  br i1 %lmore, label %ll_body, label %ll_done
ll_body:
  %lgt0 = icmp sgt i64 %li, 0
  br i1 %lgt0, label %ll_sep, label %ll_elem
ll_sep:
  %lsc = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %ll_elem
ll_elem:
  %lep = getelementptr inbounds %ArchxAny, ptr %ldat, i64 %li
  %le = load %ArchxAny, ptr %lep, align 8
  call fastcc void @archx_any_print(%ArchxAny %le, i1 false, i1 true)
  %li_next = add nuw nsw i64 %li, 1 ; archx.proof kind=loop-bound value=%li_next site=runtime detail=container print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %ll_cond
ll_done:
  %lc = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack.inline)
  br label %finish_nl
p_fnchk:
  %is_fn = icmp eq i64 %tag, 9
  br i1 %is_fn, label %p_fn, label %p_chk_user
p_chk_user:
  %is_user = icmp eq i64 %tag, 11
  br i1 %is_user, label %p_user, label %p_chk_boxed
p_chk_boxed:
  %is_boxed = icmp eq i64 %tag, 12
  br i1 %is_boxed, label %p_boxed, label %p_dictset
p_boxed:
  %bpch1 = call i32 @putchar(i32 60)
  %bpdesc = inttoptr i64 %w2 to ptr
  %bpnp_slot = getelementptr inbounds { ptr, ptr, i64, i64, i64 }, ptr %bpdesc, i32 0, i32 1
  %bpnp = load ptr, ptr %bpnp_slot, align 8
  %bpbnl_slot = getelementptr inbounds { ptr, ptr, i64, i64, i64 }, ptr %bpdesc, i32 0, i32 2
  %bpbnl = load i64, ptr %bpbnl_slot, align 8
  %bpname = call fastcc %ArchxStr @archx_str_from_slice(ptr %bpnp, i64 %bpbnl, ptr null)
  call fastcc void @archx_str_print(%ArchxStr %bpname, i1 false)
  call fastcc void @archx_str_drop(%ArchxStr %bpname)
  %bpch3 = call i32 @putchar(i32 62)
  br label %finish_nl

p_fn:
  %cfn = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr @.fn.repr)
  br label %finish_nl
p_user:
  %upch = call i32 @putchar(i32 60)
  %unstr = call fastcc %ArchxStr @archx_any_user_type_name(i64 %w2)
  call fastcc void @archx_str_print(%ArchxStr %unstr, i1 false)
  call fastcc void @archx_str_drop(%ArchxStr %unstr)
  %upch2 = call i32 @putchar(i32 62)
  br label %finish_nl
p_dictset:
  %draw = and i64 %w1, -4
  %dz = icmp eq i64 %draw, 0
  %is_set0 = icmp eq i64 %tag, 7
  br i1 %dz, label %ds_zero, label %ds_load
ds_zero:
  br label %ds_after
ds_load:
  %dh = inttoptr i64 %draw to ptr
  %dlen = load i64, ptr %dh, align 8
  %dkp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 5
  %dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6
  %dkeys = load ptr, ptr %dkp, align 8
  %dvals = load ptr, ptr %dvp, align 8
  br label %ds_after
ds_after:
  %dlen_p = phi i64 [ 0, %ds_zero ], [ %dlen, %ds_load ]
  %dkeys_p = phi ptr [ null, %ds_zero ], [ %dkeys, %ds_load ]
  %dvals_p = phi ptr [ null, %ds_zero ], [ %dvals, %ds_load ]
  %dlen0 = icmp eq i64 %dlen_p, 0
  %empty_set = and i1 %is_set0, %dlen0
  br i1 %empty_set, label %ds_setempty, label %ds_open
ds_setempty:
  %cse = call i32 (ptr, ...) @printf(ptr @.fmt.str.elem, ptr @.any.setempty)
  br label %finish_nl
ds_open:
  %do = call i32 (ptr, ...) @printf(ptr @.fmt.lbrace)
  %is_d = icmp eq i64 %tag, 6
  br label %dd_cond
dd_cond:
  %di = phi i64 [ 0, %ds_open ], [ %di_next, %dd_next ]
  %dmore = icmp slt i64 %di, %dlen_p
  br i1 %dmore, label %dd_body, label %dd_done
dd_body:
  %dgt0 = icmp sgt i64 %di, 0
  br i1 %dgt0, label %dd_sep, label %dd_key
dd_sep:
  %dsc = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %dd_key
dd_key:
  %dk_e = getelementptr inbounds %ArchxAny, ptr %dkeys_p, i64 %di
  %dkv = load %ArchxAny, ptr %dk_e, align 8
  call fastcc void @archx_any_print(%ArchxAny %dkv, i1 false, i1 true)
  br i1 %is_d, label %dd_val, label %dd_next
dd_val:
  %dcol = call i32 (ptr, ...) @printf(ptr @.fmt.colon)
  %dv_e = getelementptr inbounds %ArchxAny, ptr %dvals_p, i64 %di
  %dvv = load %ArchxAny, ptr %dv_e, align 8
  call fastcc void @archx_any_print(%ArchxAny %dvv, i1 false, i1 true)
  br label %dd_next
dd_next:
  %di_next = add nuw nsw i64 %di, 1 ; archx.proof kind=loop-bound value=%di_next site=runtime detail=container print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %dd_cond
dd_done:
  %dc = call i32 (ptr, ...) @printf(ptr @.fmt.rbrace)
  br label %finish_nl
finish_nl:
  br i1 %newline, label %do_nl, label %ret_done
do_nl:
  %cnl = call i32 (ptr, ...) @printf(ptr @.fmt.nl)
  br label %ret_done
ret_done:
  ret void
}

define private fastcc i64 @archx_any_len(%ArchxAny %v) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %w1 = extractvalue %ArchxAny %v, 1
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %l_str, label %chk_cont
l_str:
  %slen = and i64 %w1, 4294967295
  ret i64 %slen
chk_cont:
  %ge5 = icmp uge i64 %tag, 5
  %le7 = icmp ule i64 %tag, 7
  %ok0 = and i1 %ge5, %le7
  %is10 = icmp eq i64 %tag, 10
  %ok = or i1 %ok0, %is10
  br i1 %ok, label %l_cont, label %bad
l_cont:
  %raw = and i64 %w1, -4
  %z = icmp eq i64 %raw, 0
  br i1 %z, label %ret0, label %load_l
ret0:
  ret i64 0
load_l:
  %p = inttoptr i64 %raw to ptr
  %l = load i64, ptr %p, align 8
  ret i64 %l
bad:
  %bm = call fastcc %ArchxStr @archx_any_error_msg(i64 33, %ArchxAny %v, %ArchxAny %v)
  call fastcc void @archx_any_fail(i64 10, %ArchxStr %bm)
  ret i64 0
}

; ---- bigint (AX-027): %ArchxBig = { i64 small, ptr heap } --------------------

define private ptr @archx_big_alloc(i64 %n) {
entry:
  %bytes = mul i64 %n, 8
  %total = add i64 %bytes, 8
  %p = call noalias ptr @malloc(i64 %total)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %oom, label %ok
oom:
  call void @archx_oom_fail()
  unreachable
ok:
  ret ptr %p
}

; Heap form of a value, borrowing an existing heap pointer or copying a small one.
; The result must not be freed unless it was freshly allocated (i.e. the input was small).
define private fastcc ptr @archx_big_promote(%ArchxBig %a) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %mk, label %ret
mk:
  %v = extractvalue %ArchxBig %a, 0
  %p = call ptr @archx_big_alloc(i64 1)
  %mag = call i64 @llvm.abs.i64(i64 %v, i1 false)
  %lp = getelementptr i64, ptr %p, i64 1
  store i64 %mag, ptr %lp, align 8
  %iszero = icmp eq i64 %v, 0
  %isneg = icmp slt i64 %v, 0
  %n = select i1 %iszero, i64 0, i64 1
  %sn = sub i64 0, %n
  %ln = select i1 %isneg, i64 %sn, i64 %n
  store i64 %ln, ptr %p, align 8
  ret ptr %p
ret:
  ret ptr %h
}

; Free the promote result only when it was freshly made.
define private fastcc void @archx_big_maybe_free(ptr %h, i1 %fresh) {
entry:
  br i1 %fresh, label %go, label %done
go:
  call void @free(ptr %h)
  ret void
done:
  ret void
}

; Effective limb count (strips zero top limbs; reads only).
define private fastcc i64 @archx_big_mag_len(ptr %a, i64 %n) {
entry:
  %i = alloca i64, align 8
  store i64 %n, ptr %i, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %big = icmp sgt i64 %iv, 1
  br i1 %big, label %chk, label %fin
chk:
  %lp = getelementptr i64, ptr %a, i64 %iv
  %lv = load i64, ptr %lp, align 8
  %isz = icmp eq i64 %lv, 0
  br i1 %isz, label %dec, label %fin
dec:
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i, align 8
  br label %loop
fin:
  %rv = load i64, ptr %i, align 8
  ret i64 %rv
}

; Compare magnitudes: limb counts %an / %bn are absolute. Returns -1, 0 or 1.
define private fastcc i64 @archx_big_mag_cmp(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %gt = icmp sgt i64 %an, %bn
  br i1 %gt, label %ret1, label %chk_lt
chk_lt:
  %lt = icmp slt i64 %an, %bn
  br i1 %lt, label %retm1, label %init
init:
  %i = alloca i64, align 8
  store i64 %an, ptr %i, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %cont = icmp sgt i64 %iv, 0
  br i1 %cont, label %body, label %ret0
body:
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i, align 8
  %ap = getelementptr i64, ptr %a, i64 %iv
  %bp = getelementptr i64, ptr %b, i64 %iv
  %av = load i64, ptr %ap, align 8
  %bv = load i64, ptr %bp, align 8
  %agt = icmp ugt i64 %av, %bv
  br i1 %agt, label %ret1, label %chk_lt2
chk_lt2:
  %alt = icmp ult i64 %av, %bv
  br i1 %alt, label %retm1, label %loop
ret1:
  ret i64 1
retm1:
  ret i64 -1
ret0:
  ret i64 0
}

; Normalize a freshly computed magnitude buffer: trims zero top limbs and maps a single zero limb
; to length 0 (canonical zero). Writes the (positive) length word and returns the buffer.
define private fastcc ptr @archx_big_mag_finish(ptr %r, i64 %n) {
entry:
  %eff = call fastcc i64 @archx_big_mag_len(ptr %r, i64 %n)
  %is1 = icmp eq i64 %eff, 1
  br i1 %is1, label %chk0, label %store
chk0:
  %l0p = getelementptr i64, ptr %r, i64 1
  %l0 = load i64, ptr %l0p, align 8
  %isz = icmp eq i64 %l0, 0
  br i1 %isz, label %zero, label %store
zero:
  store i64 0, ptr %r, align 8
  ret ptr %r
store:
  store i64 %eff, ptr %r, align 8
  ret ptr %r
}

; Magnitude add: fresh normalized buffer, positive length word.
define private fastcc ptr @archx_big_mag_add(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %sw = icmp slt i64 %an, %bn
  %a2 = select i1 %sw, ptr %b, ptr %a
  %b2 = select i1 %sw, ptr %a, ptr %b
  %an2 = select i1 %sw, i64 %bn, i64 %an
  %bn2 = select i1 %sw, i64 %an, i64 %bn
  %rn1 = add i64 %an2, 1
  %r = call ptr @archx_big_alloc(i64 %rn1)
  %i = alloca i64, align 8
  %carry = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %carry, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %done = icmp sge i64 %iv, %an2
  br i1 %done, label %tail, label %body
body:
  %api = add i64 %iv, 1
  %ap = getelementptr i64, ptr %a2, i64 %api
  %av = load i64, ptr %ap, align 8
  %hasb = icmp slt i64 %iv, %bn2
  br i1 %hasb, label %lb, label %nolb
lb:
  %bpi = add i64 %iv, 1
  %bp = getelementptr i64, ptr %b2, i64 %bpi
  %bv1 = load i64, ptr %bp, align 8
  br label %sum
nolb:
  br label %sum
sum:
  %bv = phi i64 [ %bv1, %lb ], [ 0, %nolb ]
  %s0 = call { i64, i1 } @llvm.uadd.with.overflow.i64(i64 %av, i64 %bv)
  %s1 = extractvalue { i64, i1 } %s0, 0
  %c1 = extractvalue { i64, i1 } %s0, 1
  %c0 = load i64, ptr %carry, align 8
  %s2 = call { i64, i1 } @llvm.uadd.with.overflow.i64(i64 %s1, i64 %c0)
  %s3 = extractvalue { i64, i1 } %s2, 0
  %c2 = extractvalue { i64, i1 } %s2, 1
  %c3 = zext i1 %c1 to i64
  %c4 = zext i1 %c2 to i64
  %c5 = or i64 %c3, %c4
  store i64 %c5, ptr %carry, align 8
  %rpi = add i64 %iv, 1
  %rp = getelementptr i64, ptr %r, i64 %rpi
  store i64 %s3, ptr %rp, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
tail:
  %cf = load i64, ptr %carry, align 8
  %tpi = add i64 %an2, 1
  %tp = getelementptr i64, ptr %r, i64 %tpi
  store i64 %cf, ptr %tp, align 8
  %res = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %rn1)
  ret ptr %res
}

; Magnitude subtract: requires |a| >= |b|. Fresh normalized buffer.
define private fastcc ptr @archx_big_mag_sub(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %r = call ptr @archx_big_alloc(i64 %an)
  %i = alloca i64, align 8
  %bor = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %bor, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %done = icmp sge i64 %iv, %an
  br i1 %done, label %tail, label %body
body:
  %api = add i64 %iv, 1
  %ap = getelementptr i64, ptr %a, i64 %api
  %av = load i64, ptr %ap, align 8
  %hasb = icmp slt i64 %iv, %bn
  br i1 %hasb, label %lb, label %nolb
lb:
  %bpi = add i64 %iv, 1
  %bp = getelementptr i64, ptr %b, i64 %bpi
  %bv1 = load i64, ptr %bp, align 8
  br label %sum
nolb:
  br label %sum
sum:
  %bv = phi i64 [ %bv1, %lb ], [ 0, %nolb ]
  %s0 = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %av, i64 %bv)
  %d0 = extractvalue { i64, i1 } %s0, 0
  %b1o = extractvalue { i64, i1 } %s0, 1
  %bw = load i64, ptr %bor, align 8
  %s2 = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %d0, i64 %bw)
  %d1 = extractvalue { i64, i1 } %s2, 0
  %b2o = extractvalue { i64, i1 } %s2, 1
  %b3 = zext i1 %b1o to i64
  %b4 = zext i1 %b2o to i64
  %b5 = or i64 %b3, %b4
  store i64 %b5, ptr %bor, align 8
  %rpi = add i64 %iv, 1
  %rp = getelementptr i64, ptr %r, i64 %rpi
  store i64 %d1, ptr %rp, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
tail:
  %res = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %an)
  ret ptr %res
}

; Magnitude multiply (schoolbook, comba limb products split at 2^63): fresh normalized buffer.
define private fastcc ptr @archx_big_mag_mul(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %rn = add i64 %an, %bn
  %r = call ptr @archx_big_alloc(i64 %rn)
  ; zero the limb area
  %zi = alloca i64, align 8
  store i64 0, ptr %zi, align 8
  br label %zloop
zloop:
  %zv = load i64, ptr %zi, align 8
  %zdone = icmp sge i64 %zv, %rn
  br i1 %zdone, label %outer, label %zbody
zbody:
  %zpi = add i64 %zv, 1
  %zp = getelementptr i64, ptr %r, i64 %zpi
  store i64 0, ptr %zp, align 8
  %znext = add i64 %zv, 1
  store i64 %znext, ptr %zi, align 8
  br label %zloop
outer:
  %i = alloca i64, align 8
  store i64 0, ptr %i, align 8
  br label %oloop
oloop:
  %iv = load i64, ptr %i, align 8
  %odone = icmp sge i64 %iv, %an
  br i1 %odone, label %fin, label %obody
obody:
  %api = add i64 %iv, 1
  %ap = getelementptr i64, ptr %a, i64 %api
  %av = load i64, ptr %ap, align 8
  %j = alloca i64, align 8
  ; Carry is hi:lo (u64 each) — products/sums are split at 2^63 so no i128 or carry flags.
  %cahi = alloca i64, align 8
  %calo = alloca i64, align 8
  store i64 0, ptr %j, align 8
  store i64 0, ptr %cahi, align 8
  store i64 0, ptr %calo, align 8
  br label %iloop
iloop:
  %jv = load i64, ptr %j, align 8
  %jdone = icmp sge i64 %jv, %bn
  br i1 %jdone, label %itail, label %ibody
ibody:
  %bpi = add i64 %jv, 1
  %bp = getelementptr i64, ptr %b, i64 %bpi
  %bv = load i64, ptr %bp, align 8
  %ij = add i64 %iv, %jv
  %rpi = add i64 %ij, 1
  %rp = getelementptr i64, ptr %r, i64 %rpi
  %rv = load i64, ptr %rp, align 8
  ; limb product av*bv via 32-bit halves (comba)
  %alo32 = and i64 %av, 4294967295
  %ahi32 = lshr i64 %av, 32
  %blo32 = and i64 %bv, 4294967295
  %bhi32 = lshr i64 %bv, 32
  %pp0 = mul i64 %alo32, %blo32
  %pp1 = mul i64 %ahi32, %blo32
  %pp2 = mul i64 %alo32, %bhi32
  %pp3 = mul i64 %ahi32, %bhi32
  %m0 = lshr i64 %pp0, 32
  %m1 = and i64 %pp1, 4294967295
  %m2 = add i64 %m0, %m1
  %m3 = and i64 %pp2, 4294967295
  %m4 = add i64 %m2, %m3
  %p_lo0 = shl i64 %m4, 32
  %p_lo1 = and i64 %pp0, 4294967295
  %p_lo = or i64 %p_lo0, %p_lo1
  %c0a = lshr i64 %m4, 32
  %c0b = lshr i64 %pp1, 32
  %c0c = lshr i64 %pp2, 32
  %c0d = add i64 %c0b, %c0c
  %c0e = add i64 %c0d, %c0a
  %p_hi = add i64 %pp3, %c0e
  ; limb = (p_lo + rv + C) mod 2^64, newC = p_hi + overflow + (C >> 64), with the carry C
  ; held as (cahi:calo) = cahi*2^63 + calo. Two wrapped adds detect their own overflow.
  %clov = load i64, ptr %calo, align 8
  %chiv = load i64, ptr %cahi, align 8
  %cbit = and i64 %chiv, 1
  %cbith = shl i64 %cbit, 63
  %cm64 = or i64 %cbith, %clov
  %s0 = add i64 %p_lo, %rv
  %s0c = icmp ult i64 %s0, %p_lo
  %s0ca = zext i1 %s0c to i64
  %s1 = add i64 %s0, %cm64
  %s1c = icmp ult i64 %s1, %s0
  %s1ca = zext i1 %s1c to i64
  %lowcy = add i64 %s0ca, %s1ca
  store i64 %s1, ptr %rp, align 8
  ; newC = p_hi + lowcy + (chiv >> 1), accumulated 63-split so nothing wraps
  %chi64 = lshr i64 %chiv, 1
  %tadd = add i64 %lowcy, %chi64
  %phlo = and i64 %p_hi, 9223372036854775807
  %phhi = lshr i64 %p_hi, 63
  %talo = and i64 %tadd, 9223372036854775807
  %tahi = lshr i64 %tadd, 63
  %sa = add i64 %phlo, %talo
  %sac = lshr i64 %sa, 63
  %nclo = and i64 %sa, 9223372036854775807
  %nchi0 = add i64 %phhi, %tahi
  %nchi = add i64 %nchi0, %sac
  store i64 %nchi, ptr %cahi, align 8
  store i64 %nclo, ptr %calo, align 8
  %jnext = add i64 %jv, 1
  store i64 %jnext, ptr %j, align 8
  br label %iloop
itail:
  %cfh = load i64, ptr %cahi, align 8
  %cfl = load i64, ptr %calo, align 8
  %cfh1 = shl i64 %cfh, 63
  %cfin = or i64 %cfh1, %cfl
  %ib = add i64 %iv, %bn
  %cpi = add i64 %ib, 1
  %cp = getelementptr i64, ptr %r, i64 %cpi
  store i64 %cfin, ptr %cp, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %oloop
fin:
  %res = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %rn)
  ret ptr %res
}

; Magnitude divide by a single nonzero limb: fresh normalized quotient + u64 remainder.
define private fastcc { ptr, i64 } @archx_big_mag_divmod_small(ptr %a, i64 %an, i64 %d) {
entry:
  %q = call ptr @archx_big_alloc(i64 %an)
  %i = alloca i64, align 8
  ; Bit-serial long division: 64 iterations per limb, every intermediate a plain u64.
  ; d is the divisor magnitude as raw bits (callers pass |d|, so i64::MIN reads as 2^63);
  ; the invariant r < d <= 2^63 keeps r*2+1 inside u64.
  %r = alloca i64, align 8
  %bit = alloca i64, align 8
  %qd_acc = alloca i64, align 8
  store i64 %an, ptr %i, align 8
  store i64 0, ptr %r, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %cont = icmp sgt i64 %iv, 0
  br i1 %cont, label %body, label %fin
body:
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i, align 8
  %ap = getelementptr i64, ptr %a, i64 %iv
  %av = load i64, ptr %ap, align 8
  store i64 64, ptr %bit, align 8
  store i64 0, ptr %qd_acc, align 8
  br label %bitloop
bitloop:
  %bv = load i64, ptr %bit, align 8
  %bcont = icmp sgt i64 %bv, 0
  br i1 %bcont, label %bitbody, label %bitfin
bitbody:
  %bm1 = sub i64 %bv, 1
  store i64 %bm1, ptr %bit, align 8
  %rv = load i64, ptr %r, align 8
  %r2 = shl i64 %rv, 1
  %shf = lshr i64 %av, %bm1
  %b1 = and i64 %shf, 1
  %rn = add i64 %r2, %b1
  %ge = icmp uge i64 %rn, %d
  %rsub = sub i64 %rn, %d
  %rfin = select i1 %ge, i64 %rsub, i64 %rn
  store i64 %rfin, ptr %r, align 8
  %qb = zext i1 %ge to i64
  %qsh = shl i64 %qb, %bm1
  %qa = load i64, ptr %qd_acc, align 8
  %qn2 = or i64 %qa, %qsh
  store i64 %qn2, ptr %qd_acc, align 8
  br label %bitloop
bitfin:
  %qd = load i64, ptr %qd_acc, align 8
  %qp = getelementptr i64, ptr %q, i64 %iv
  store i64 %qd, ptr %qp, align 8
  br label %loop
fin:
  %qn = call fastcc ptr @archx_big_mag_finish(ptr %q, i64 %an)
  %rf = load i64, ptr %r, align 8
  %out0 = insertvalue { ptr, i64 } poison, ptr %qn, 0
  %out1 = insertvalue { ptr, i64 } %out0, i64 %rf, 1
  ret { ptr, i64 } %out1
}

; In-place magnitude subtract (requires r >= b over r's fixed %rn slots).
define private fastcc void @archx_big_mag_sub_ip(ptr %r, i64 %rn, ptr %b, i64 %bn) {
entry:
  %i = alloca i64, align 8
  %bor = alloca i64, align 8
  store i64 0, ptr %i, align 8
  store i64 0, ptr %bor, align 8
  br label %loop
loop:
  %iv = load i64, ptr %i, align 8
  %done = icmp sge i64 %iv, %rn
  br i1 %done, label %fin, label %body
body:
  %api = add i64 %iv, 1
  %rp = getelementptr i64, ptr %r, i64 %api
  %av = load i64, ptr %rp, align 8
  %hasb = icmp slt i64 %iv, %bn
  br i1 %hasb, label %lb, label %nolb
lb:
  %bpi = add i64 %iv, 1
  %bp = getelementptr i64, ptr %b, i64 %bpi
  %bv1 = load i64, ptr %bp, align 8
  br label %sum
nolb:
  br label %sum
sum:
  %bv = phi i64 [ %bv1, %lb ], [ 0, %nolb ]
  %s0 = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %av, i64 %bv)
  %d0 = extractvalue { i64, i1 } %s0, 0
  %b1o = extractvalue { i64, i1 } %s0, 1
  %bw = load i64, ptr %bor, align 8
  %s2 = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %d0, i64 %bw)
  %d1 = extractvalue { i64, i1 } %s2, 0
  %b2o = extractvalue { i64, i1 } %s2, 1
  %b3 = zext i1 %b1o to i64
  %b4 = zext i1 %b2o to i64
  %b5 = or i64 %b3, %b4
  store i64 %b5, ptr %bor, align 8
  store i64 %d1, ptr %rp, align 8
  %inext = add i64 %iv, 1
  store i64 %inext, ptr %i, align 8
  br label %loop
fin:
  ret void
}

; General magnitude divmod (bitwise long division): fresh q (up to %an limbs) and r.
define private fastcc { ptr, ptr } @archx_big_mag_divmod(ptr %a, i64 %an, ptr %b, i64 %bn) {
entry:
  %q = call ptr @archx_big_alloc(i64 %an)
  %rn1 = add i64 %an, 1
  %r = call ptr @archx_big_alloc(i64 %rn1)
  ; zero q and r limb areas
  %zi = alloca i64, align 8
  store i64 0, ptr %zi, align 8
  br label %zloop
zloop:
  %zv = load i64, ptr %zi, align 8
  %zdone = icmp sge i64 %zv, %rn1
  br i1 %zdone, label %zq, label %zbody
zbody:
  %zrpi = add i64 %zv, 1
  %zrp = getelementptr i64, ptr %r, i64 %zrpi
  store i64 0, ptr %zrp, align 8
  %hasq = icmp slt i64 %zv, %an
  br i1 %hasq, label %zqb, label %znext
zqb:
  %zqp = getelementptr i64, ptr %q, i64 %zrpi
  store i64 0, ptr %zqp, align 8
  br label %znext
znext:
  %ziv = add i64 %zv, 1
  store i64 %ziv, ptr %zi, align 8
  br label %zloop
zq:
  %nbits = mul i64 %an, 64
  %k = alloca i64, align 8
  store i64 %nbits, ptr %k, align 8
  br label %kloop
kloop:
  %kv = load i64, ptr %k, align 8
  %kcont = icmp sgt i64 %kv, 0
  br i1 %kcont, label %kbody, label %kfin
kbody:
  %km1 = sub i64 %kv, 1
  store i64 %km1, ptr %k, align 8
  ; r <<= 1 over rn1 slots
  %t = alloca i64, align 8
  %cry = alloca i64, align 8
  store i64 0, ptr %t, align 8
  store i64 0, ptr %cry, align 8
  br label %shloop
shloop:
  %tv = load i64, ptr %t, align 8
  %tdone = icmp sge i64 %tv, %rn1
  br i1 %tdone, label %shdone, label %shbody
shbody:
  %tpi = add i64 %tv, 1
  %tp = getelementptr i64, ptr %r, i64 %tpi
  %v = load i64, ptr %tp, align 8
  %cout = lshr i64 %v, 63
  %cin = load i64, ptr %cry, align 8
  %v1 = shl i64 %v, 1
  %v2 = or i64 %v1, %cin
  store i64 %v2, ptr %tp, align 8
  store i64 %cout, ptr %cry, align 8
  %tnext = add i64 %tv, 1
  store i64 %tnext, ptr %t, align 8
  br label %shloop
shdone:
  ; set bit 0 of r to bit km1 of a
  %limbix = udiv i64 %km1, 64
  %bitix = urem i64 %km1, 64
  %alpi = add i64 %limbix, 1
  %alp = getelementptr i64, ptr %a, i64 %alpi
  %alv = load i64, ptr %alp, align 8
  %bit = lshr i64 %alv, %bitix
  %bit1 = and i64 %bit, 1
  %r1p = getelementptr i64, ptr %r, i64 1
  %r1v = load i64, ptr %r1p, align 8
  %r1n = or i64 %r1v, %bit1
  store i64 %r1n, ptr %r1p, align 8
  ; if r >= b: r -= b and set q bit
  %reff = call fastcc i64 @archx_big_mag_len(ptr %r, i64 %rn1)
  %cmp = call fastcc i64 @archx_big_mag_cmp(ptr %r, i64 %reff, ptr %b, i64 %bn)
  %ge = icmp sge i64 %cmp, 0
  br i1 %ge, label %sub, label %kloop
sub:
  call fastcc void @archx_big_mag_sub_ip(ptr %r, i64 %rn1, ptr %b, i64 %bn)
  %one = shl i64 1, %bitix
  %qpi = add i64 %limbix, 1
  %qp = getelementptr i64, ptr %q, i64 %qpi
  %qv = load i64, ptr %qp, align 8
  %qn = or i64 %qv, %one
  store i64 %qn, ptr %qp, align 8
  br label %kloop
kfin:
  %qf = call fastcc ptr @archx_big_mag_finish(ptr %q, i64 %an)
  %rf = call fastcc ptr @archx_big_mag_finish(ptr %r, i64 %rn1)
  %out0 = insertvalue { ptr, ptr } poison, ptr %qf, 0
  %out1 = insertvalue { ptr, ptr } %out0, ptr %rf, 1
  ret { ptr, ptr } %out1
}

; Signed add of two heap forms (when %negb, %b is subtracted). Fresh result buffer; inputs
; untouched. Applies the sign to the result's length word.
define private fastcc ptr @archx_big_sadd(ptr %a, ptr %b, i1 %negb) {
entry:
  %al = load i64, ptr %a, align 8
  %bl0 = load i64, ptr %b, align 8
  %bln = sub i64 0, %bl0
  %bl = select i1 %negb, i64 %bln, i64 %bl0
  %an = call i64 @llvm.abs.i64(i64 %al, i1 false)
  %bn = call i64 @llvm.abs.i64(i64 %bl, i1 false)
  %aneg = icmp slt i64 %al, 0
  %bneg = icmp slt i64 %bl, 0
  %samesign = icmp eq i1 %aneg, %bneg
  br i1 %samesign, label %add, label %sub
add:
  %ra = call fastcc ptr @archx_big_mag_add(ptr %a, i64 %an, ptr %b, i64 %bn)
  br i1 %aneg, label %anegate, label %adone
anegate:
  %alnv = load i64, ptr %ra, align 8
  %alnn = sub i64 0, %alnv
  store i64 %alnn, ptr %ra, align 8
  br label %adone
adone:
  ret ptr %ra
sub:
  %c = call fastcc i64 @archx_big_mag_cmp(ptr %a, i64 %an, ptr %b, i64 %bn)
  %is0 = icmp eq i64 %c, 0
  %ispos = icmp sgt i64 %c, 0
  br i1 %is0, label %zero, label %nz
zero:
  %z = call ptr @archx_big_alloc(i64 0)
  store i64 0, ptr %z, align 8
  ret ptr %z
nz:
  br i1 %ispos, label %abig, label %bbig
abig:
  %rab = call fastcc ptr @archx_big_mag_sub(ptr %a, i64 %an, ptr %b, i64 %bn)
  br i1 %aneg, label %aneg2, label %adone2
aneg2:
  %alv = load i64, ptr %rab, align 8
  %aln2 = sub i64 0, %alv
  store i64 %aln2, ptr %rab, align 8
  br label %adone2
adone2:
  ret ptr %rab
bbig:
  %rbb = call fastcc ptr @archx_big_mag_sub(ptr %b, i64 %bn, ptr %a, i64 %an)
  br i1 %bneg, label %bneg2, label %bdone2
bneg2:
  %blv = load i64, ptr %rbb, align 8
  %bln2 = sub i64 0, %blv
  store i64 %bln2, ptr %rbb, align 8
  br label %bdone2
bdone2:
  ret ptr %rbb
}

define private fastcc %ArchxBig @archx_bigint_wrap(ptr %heap) {
entry:
  %r0 = insertvalue %ArchxBig poison, i64 0, 0
  %r1 = insertvalue %ArchxBig %r0, ptr %heap, 1
  ret %ArchxBig %r1
}

define private fastcc %ArchxBig @archx_bigint_add(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %an = icmp eq ptr %ah, null
  %bn = icmp eq ptr %bh, null
  %both = and i1 %an, %bn
  br i1 %both, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  %bv = extractvalue %ArchxBig %b, 0
  %s = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %av, i64 %bv)
  %v = extractvalue { i64, i1 } %s, 0
  %of = extractvalue { i64, i1 } %s, 1
  br i1 %of, label %general, label %done_small
done_small:
  %r0 = insertvalue %ArchxBig poison, i64 %v, 0
  %r1 = insertvalue %ArchxBig %r0, ptr null, 1
  ret %ArchxBig %r1
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %r = call fastcc ptr @archx_big_sadd(ptr %pa, ptr %pb, i1 false)
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %r)
  ret %ArchxBig %w
}

define private fastcc %ArchxBig @archx_bigint_sub(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %an = icmp eq ptr %ah, null
  %bn = icmp eq ptr %bh, null
  %both = and i1 %an, %bn
  br i1 %both, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  %bv = extractvalue %ArchxBig %b, 0
  %s = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 %av, i64 %bv)
  %v = extractvalue { i64, i1 } %s, 0
  %of = extractvalue { i64, i1 } %s, 1
  br i1 %of, label %general, label %done_small
done_small:
  %r0 = insertvalue %ArchxBig poison, i64 %v, 0
  %r1 = insertvalue %ArchxBig %r0, ptr null, 1
  ret %ArchxBig %r1
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %r = call fastcc ptr @archx_big_sadd(ptr %pa, ptr %pb, i1 true)
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %r)
  ret %ArchxBig %w
}

define private fastcc %ArchxBig @archx_bigint_mul(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %an = icmp eq ptr %ah, null
  %bn = icmp eq ptr %bh, null
  %both = and i1 %an, %bn
  br i1 %both, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  %bv = extractvalue %ArchxBig %b, 0
  %s = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %av, i64 %bv)
  %v = extractvalue { i64, i1 } %s, 0
  %of = extractvalue { i64, i1 } %s, 1
  br i1 %of, label %general, label %done_small
done_small:
  %r0 = insertvalue %ArchxBig poison, i64 %v, 0
  %r1 = insertvalue %ArchxBig %r0, ptr null, 1
  ret %ArchxBig %r1
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %al = load i64, ptr %pa, align 8
  %bl = load i64, ptr %pb, align 8
  %an2 = call i64 @llvm.abs.i64(i64 %al, i1 false)
  %bn2 = call i64 @llvm.abs.i64(i64 %bl, i1 false)
  %azero = icmp eq i64 %al, 0
  %bzero = icmp eq i64 %bl, 0
  %anyz = or i1 %azero, %bzero
  br i1 %anyz, label %zero, label %go
zero:
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  ret %ArchxBig zeroinitializer
go:
  %r = call fastcc ptr @archx_big_mag_mul(ptr %pa, i64 %an2, ptr %pb, i64 %bn2)
  %aneg = icmp slt i64 %al, 0
  %bneg = icmp slt i64 %bl, 0
  %rneg = xor i1 %aneg, %bneg
  br i1 %rneg, label %neg, label %fin
neg:
  %rl = load i64, ptr %r, align 8
  %rln = sub i64 0, %rl
  store i64 %rln, ptr %r, align 8
  br label %fin
fin:
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %r)
  ret %ArchxBig %w
}

define private fastcc i64 @archx_bigint_cmp(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %an = icmp eq ptr %ah, null
  %bn = icmp eq ptr %bh, null
  %both = and i1 %an, %bn
  br i1 %both, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  %bv = extractvalue %ArchxBig %b, 0
  %gt = icmp sgt i64 %av, %bv
  %lt = icmp slt i64 %av, %bv
  %g1 = select i1 %gt, i64 1, i64 0
  %l1 = select i1 %lt, i64 -1, i64 0
  %r = select i1 %gt, i64 %g1, i64 %l1
  ret i64 %r
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %al = load i64, ptr %pa, align 8
  %bl = load i64, ptr %pb, align 8
  ; sign ranks: -1, 0 (len 0), +1
  %asgn0 = icmp sgt i64 %al, 0
  %asgn1 = icmp slt i64 %al, 0
  %as2 = select i1 %asgn0, i64 1, i64 0
  %as3 = select i1 %asgn1, i64 -1, i64 %as2
  %bsgn0 = icmp sgt i64 %bl, 0
  %bsgn1 = icmp slt i64 %bl, 0
  %bs2 = select i1 %bsgn0, i64 1, i64 0
  %bs3 = select i1 %bsgn1, i64 -1, i64 %bs2
  %sdiff = icmp ne i64 %as3, %bs3
  br i1 %sdiff, label %by_sign, label %by_mag
by_sign:
  %res0 = icmp sgt i64 %as3, %bs3
  %res1 = select i1 %res0, i64 1, i64 -1
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  ret i64 %res1
by_mag:
  %an2 = call i64 @llvm.abs.i64(i64 %al, i1 false)
  %bn2 = call i64 @llvm.abs.i64(i64 %bl, i1 false)
  %c = call fastcc i64 @archx_big_mag_cmp(ptr %pa, i64 %an2, ptr %pb, i64 %bn2)
  %neg = icmp slt i64 %al, 0
  %cn = sub i64 0, %c
  %cf = select i1 %neg, i64 %cn, i64 %c
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bn)
  ret i64 %cf
}

; AX-027: equality/hash for dict/set keys (family kind 3). Hash mirrors the any-hash bigint arms
; so equal values agree regardless of small/heap single-limb representation.
define private fastcc i64 @archx_bigint_hash(%ArchxBig %a) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %h_small, label %h_heap
h_small:
  %v = extractvalue %ArchxBig %a, 0
  %r = call fastcc i64 @archx_hash_i64(i64 %v)
  ret i64 %r
h_heap:
  %ln = load i64, ptr %h, align 8
  %neg = icmp slt i64 %ln, 0
  %ab0 = sub i64 0, %ln
  %n = select i1 %neg, i64 %ab0, i64 %ln
  %is1 = icmp eq i64 %n, 1
  br i1 %is1, label %h_one, label %h_many
h_one:
  %lp = getelementptr i64, ptr %h, i64 1
  %lv = load i64, ptr %lp, align 8
  %nv = sub i64 0, %lv
  %signed = select i1 %neg, i64 %nv, i64 %lv
  %r1 = call fastcc i64 @archx_hash_i64(i64 %signed)
  ret i64 %r1
h_many:
  %i_slot = alloca i64, align 8
  %acc_slot = alloca i64, align 8
  store i64 %n, ptr %i_slot, align 8
  store i64 %n, ptr %acc_slot, align 8
  br label %h_loop
h_loop:
  %iv = load i64, ptr %i_slot, align 8
  %more = icmp sgt i64 %iv, 0
  br i1 %more, label %h_body, label %h_done
h_body:
  %lp2 = getelementptr i64, ptr %h, i64 %iv
  %lv2 = load i64, ptr %lp2, align 8
  %acc = load i64, ptr %acc_slot, align 8
  %m = mul i64 %acc, 1000003
  %x = xor i64 %m, %lv2
  store i64 %x, ptr %acc_slot, align 8
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i_slot, align 8
  br label %h_loop
h_done:
  %af = load i64, ptr %acc_slot, align 8
  %nacc = sub i64 0, %af
  %f = select i1 %neg, i64 %nacc, i64 %af
  %r2 = call fastcc i64 @archx_hash_i64(i64 %f)
  ret i64 %r2
}

define private fastcc ptr @archx_big_from_i64_heap(i64 %v) {
entry:
  %p = call ptr @archx_big_alloc(i64 1)
  %mag = call i64 @llvm.abs.i64(i64 %v, i1 false)
  %lp = getelementptr i64, ptr %p, i64 1
  store i64 %mag, ptr %lp, align 8
  %iszero = icmp eq i64 %v, 0
  %isneg = icmp slt i64 %v, 0
  %n = select i1 %iszero, i64 0, i64 1
  %sn = sub i64 0, %n
  %ln = select i1 %isneg, i64 %sn, i64 %n
  store i64 %ln, ptr %p, align 8
  ret ptr %p
}

; Python-floored division and modulo. Returns { q, r } as freshly owned heap buffers.
define private fastcc { ptr, ptr } @archx_bigint_divmod(%ArchxBig %a, %ArchxBig %b) {
entry:
  %ah = extractvalue %ArchxBig %a, 1
  %bh = extractvalue %ArchxBig %b, 1
  %bv0 = extractvalue %ArchxBig %b, 0
  %bhz = icmp eq ptr %bh, null
  br i1 %bhz, label %chk_small, label %chk_heap
chk_small:
  %bvz = icmp eq i64 %bv0, 0
  br i1 %bvz, label %dz, label %bok
chk_heap:
  ; b is big: zero only when its length word is 0
  %bl0 = load i64, ptr %bh, align 8
  %blz = icmp eq i64 %bl0, 0
  br i1 %blz, label %dz, label %bok
dz:
  call void @archx_div_zero_fail()
  unreachable
bok:
  %an0 = icmp eq ptr %ah, null
  %both_small = and i1 %an0, %bhz
  br i1 %both_small, label %small, label %general
small:
  %av = extractvalue %ArchxBig %a, 0
  ; i64::MIN / -1 overflows; route through the big path
  %ismin = icmp eq i64 %av, -9223372036854775808
  %ism1 = icmp eq i64 %bv0, -1
  %edge = and i1 %ismin, %ism1
  br i1 %edge, label %general, label %sdiv
sdiv:
  %q0 = sdiv i64 %av, %bv0
  %r0 = srem i64 %av, %bv0
  %rnz = icmp ne i64 %r0, 0
  %rneg = icmp slt i64 %r0, 0
  %bneg = icmp slt i64 %bv0, 0
  %differ = xor i1 %rneg, %bneg
  %adj = and i1 %rnz, %differ
  br i1 %adj, label %sadj, label %snofix
snofix:
  %q1s = call fastcc ptr @archx_big_from_i64_heap(i64 %q0)
  %r1s = call fastcc ptr @archx_big_from_i64_heap(i64 %r0)
  br label %spack
sadj:
  %q0a = sub i64 %q0, 1
  %r0a = add i64 %r0, %bv0
  %q1a = call fastcc ptr @archx_big_from_i64_heap(i64 %q0a)
  %r1a = call fastcc ptr @archx_big_from_i64_heap(i64 %r0a)
  br label %spack
spack:
  %q1 = phi ptr [ %q1s, %snofix ], [ %q1a, %sadj ]
  %r1 = phi ptr [ %r1s, %snofix ], [ %r1a, %sadj ]
  %pair0 = insertvalue { ptr, ptr } poison, ptr %q1, 0
  %pair1 = insertvalue { ptr, ptr } %pair0, ptr %r1, 1
  ret { ptr, ptr } %pair1
general:
  %pa = call fastcc ptr @archx_big_promote(%ArchxBig %a)
  %pb = call fastcc ptr @archx_big_promote(%ArchxBig %b)
  %al = load i64, ptr %pa, align 8
  %bl = load i64, ptr %pb, align 8
  %an = call i64 @llvm.abs.i64(i64 %al, i1 false)
  %bn = call i64 @llvm.abs.i64(i64 %bl, i1 false)
  %bsmall = icmp eq i64 %bn, 1
  br i1 %bsmall, label %dchk, label %dbig
dchk:
  ; AX-069: the bit-serial small path assumes r < d <= 2^63 so r*2+1 fits u64. A single
  ; limb with bit 63 set is a valid bigint magnitude in (2^63, 2^64); send it to the
  ; general limb divider instead of letting the shift overflow.
  %blp = getelementptr i64, ptr %pb, i64 1
  %dl = load i64, ptr %blp, align 8
  %dpos = icmp sgt i64 %dl, 0
  br i1 %dpos, label %dsmall, label %dbig
dsmall:
  %dm = call fastcc { ptr, i64 } @archx_big_mag_divmod_small(ptr %pa, i64 %an, i64 %dl)
  %qms = extractvalue { ptr, i64 } %dm, 0
  %rms = extractvalue { ptr, i64 } %dm, 1
  %rms1 = call fastcc ptr @archx_big_from_i64_heap(i64 %rms)
  br label %have_qr
dbig:
  %dm2 = call fastcc { ptr, ptr } @archx_big_mag_divmod(ptr %pa, i64 %an, ptr %pb, i64 %bn)
  %qmb = extractvalue { ptr, ptr } %dm2, 0
  %rmb = extractvalue { ptr, ptr } %dm2, 1
  br label %have_qr
have_qr:
  %qm = phi ptr [ %qms, %dsmall ], [ %qmb, %dbig ]
  %rm = phi ptr [ %rms1, %dsmall ], [ %rmb, %dbig ]
  ; apply truncated signs: q sign = al sign xor bl sign, r sign = al sign
  %aneg = icmp slt i64 %al, 0
  %bneg2 = icmp slt i64 %bl, 0
  %qneg = xor i1 %aneg, %bneg2
  br i1 %qneg, label %qnegate, label %qdone
qnegate:
  %ql0 = load i64, ptr %qm, align 8
  %qln = sub i64 0, %ql0
  store i64 %qln, ptr %qm, align 8
  br label %qdone
qdone:
  br i1 %aneg, label %rnegate, label %rdone
rnegate:
  %rl0 = load i64, ptr %rm, align 8
  %rln = sub i64 0, %rl0
  store i64 %rln, ptr %rm, align 8
  br label %rdone
rdone:
  ; floor fixup: r != 0 and sign(r) != sign(b) -> q -= 1, r += b
  %rl = load i64, ptr %rm, align 8
  %rz = icmp eq i64 %rl, 0
  %rneg2 = icmp slt i64 %rl, 0
  %diff2 = xor i1 %rneg2, %bneg2
  %need2 = select i1 %rz, i1 false, i1 %diff2
  br i1 %need2, label %fix, label %fin
fin:
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an0)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bhz)
  %out0 = insertvalue { ptr, ptr } poison, ptr %qm, 0
  %out1 = insertvalue { ptr, ptr } %out0, ptr %rm, 1
  ret { ptr, ptr } %out1
fix:
  %neg1 = call fastcc ptr @archx_big_from_i64_heap(i64 -1)
  %q2 = call fastcc ptr @archx_big_sadd(ptr %qm, ptr %neg1, i1 false)
  call void @free(ptr %neg1)
  call void @free(ptr %qm)
  %r2 = call fastcc ptr @archx_big_sadd(ptr %rm, ptr %pb, i1 false)
  call void @free(ptr %rm)
  call fastcc void @archx_big_maybe_free(ptr %pa, i1 %an0)
  call fastcc void @archx_big_maybe_free(ptr %pb, i1 %bhz)
  %outf0 = insertvalue { ptr, ptr } poison, ptr %q2, 0
  %outf1 = insertvalue { ptr, ptr } %outf0, ptr %r2, 1
  ret { ptr, ptr } %outf1
}

define private fastcc %ArchxBig @archx_bigint_floordiv(%ArchxBig %a, %ArchxBig %b) {
entry:
  %dm = call fastcc { ptr, ptr } @archx_bigint_divmod(%ArchxBig %a, %ArchxBig %b)
  %q = extractvalue { ptr, ptr } %dm, 0
  %r = extractvalue { ptr, ptr } %dm, 1
  call void @free(ptr %r)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %q)
  ret %ArchxBig %w
}

define private fastcc %ArchxBig @archx_bigint_mod(%ArchxBig %a, %ArchxBig %b) {
entry:
  %dm = call fastcc { ptr, ptr } @archx_bigint_divmod(%ArchxBig %a, %ArchxBig %b)
  %q = extractvalue { ptr, ptr } %dm, 0
  %r = extractvalue { ptr, ptr } %dm, 1
  call void @free(ptr %q)
  %w = call fastcc %ArchxBig @archx_bigint_wrap(ptr %r)
  ret %ArchxBig %w
}

; Narrow to i64: the CPython/Cython boundary rule — every context that needs a machine word
; (indexing, range bounds, `int`-annotated coercion) traps OverflowError-style when the value
; does not fit.
define private fastcc %ArchxStr @archx_bigint_to_str(%ArchxBig %a, ptr %reg) {
entry:
  %h = extractvalue %ArchxBig %a, 1
  %isnull = icmp eq ptr %h, null
  br i1 %isnull, label %small, label %heap
small:
  %v = extractvalue %ArchxBig %a, 0
  %s = call fastcc %ArchxStr @archx_str_from_int(i64 %v, ptr %reg)
  ret %ArchxStr %s
heap:
  %ln = load i64, ptr %h, align 8
  %an0 = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  ; scratch limb copy (the divmod loop consumes it) + digit buffer: 20 chars per limb + sign
  %wbytes = mul i64 %an0, 8
  %w0 = call ptr @archx_big_alloc(i64 %an0)
  %wb = getelementptr i8, ptr %w0, i64 8
  %hb = getelementptr i8, ptr %h, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr %wb, ptr %hb, i64 %wbytes, i1 false)
  store i64 %an0, ptr %w0, align 8
  %dmax = mul i64 %an0, 20
  %dbytes = add i64 %dmax, 2
  %dbuf = call ptr @malloc(i64 %dbytes)
  %dstart = getelementptr i8, ptr %dbuf, i64 0
  %dend = getelementptr i8, ptr %dstart, i64 %dbytes
  %pos = alloca ptr, align 8
  %wn = alloca i64, align 8
  %wslot = alloca ptr, align 8
  %di = alloca i64, align 8
  %rv = alloca i64, align 8
  %rv2 = alloca i64, align 8
  store ptr %dend, ptr %pos, align 8
  store i64 %an0, ptr %wn, align 8
  store ptr %w0, ptr %wslot, align 8
  br label %loop
loop:
  %w = load ptr, ptr %wslot, align 8
  %wcur = load i64, ptr %wn, align 8
  %dm = call fastcc { ptr, i64 } @archx_big_mag_divmod_small(ptr %w, i64 %wcur, i64 1000000000000000000)
  %qn = extractvalue { ptr, i64 } %dm, 0
  %rem = extractvalue { ptr, i64 } %dm, 1
  %qlen = load i64, ptr %qn, align 8
  %qzero = icmp eq i64 %qlen, 0
  %wdead = load ptr, ptr %wslot, align 8
  call void @free(ptr %wdead)
  store ptr %qn, ptr %wslot, align 8
  store i64 %qlen, ptr %wn, align 8
  ; write the chunk: top chunk unpadded, later chunks exactly 18 digits
  br i1 %qzero, label %top_chunk, label %pad_chunk
pad_chunk:
  store i64 0, ptr %di, align 8
  store i64 %rem, ptr %rv, align 8
  br label %padloop
padloop:
  %div = load i64, ptr %di, align 8
  %ddone = icmp sge i64 %div, 18
  br i1 %ddone, label %chunk_done, label %dbody
dbody:
  %rvv = load i64, ptr %rv, align 8
  %dig = urem i64 %rvv, 10
  %quo = udiv i64 %rvv, 10
  store i64 %quo, ptr %rv, align 8
  %ch = add i64 %dig, 48
  %ch8 = trunc i64 %ch to i8
  %p0 = load ptr, ptr %pos, align 8
  %p1 = getelementptr i8, ptr %p0, i64 -1
  store i8 %ch8, ptr %p1, align 1
  store ptr %p1, ptr %pos, align 8
  %dinext = add i64 %div, 1
  store i64 %dinext, ptr %di, align 8
  br label %padloop
top_chunk:
  store i64 %rem, ptr %rv2, align 8
  br label %toploop
toploop:
  %rvv2 = load i64, ptr %rv2, align 8
  %dig2 = urem i64 %rvv2, 10
  %quo2 = udiv i64 %rvv2, 10
  store i64 %quo2, ptr %rv2, align 8
  %chb = add i64 %dig2, 48
  %chc = trunc i64 %chb to i8
  %p2 = load ptr, ptr %pos, align 8
  %p3 = getelementptr i8, ptr %p2, i64 -1
  store i8 %chc, ptr %p3, align 1
  store ptr %p3, ptr %pos, align 8
  %more = icmp ne i64 %quo2, 0
  br i1 %more, label %toploop, label %chunk_done
chunk_done:
  br i1 %qzero, label %sign, label %loop
sign:
  %neg = icmp slt i64 %ln, 0
  br i1 %neg, label %putsign, label %emit
putsign:
  %p4 = load ptr, ptr %pos, align 8
  %p5 = getelementptr i8, ptr %p4, i64 -1
  store i8 45, ptr %p5, align 1
  store ptr %p5, ptr %pos, align 8
  br label %emit
emit:
  %wf = load ptr, ptr %wslot, align 8
  call void @free(ptr %wf)
  %ps = load ptr, ptr %pos, align 8
  %len0 = ptrtoint ptr %dend to i64
  %len1 = ptrtoint ptr %ps to i64
  %dlen = sub i64 %len0, %len1
  %str = call fastcc %ArchxStr @archx_str_from_slice(ptr %ps, i64 %dlen, ptr %reg)
  call void @free(ptr %dbuf)
  ret %ArchxStr %str
}

; Parse a decimal string (digits only, no sign) into a heap bigint.
define private fastcc i64 @archx_bigint_cmp_f64(%ArchxBig %n, double %f) {
entry:
  %unord = fcmp uno double %f, %f
  br i1 %unord, label %ret2, label %chk_small
chk_small:
  %nh = extractvalue %ArchxBig %n, 1
  %isnull = icmp eq ptr %nh, null
  br i1 %isnull, label %small, label %heap
small:
  %nv = extractvalue %ArchxBig %n, 0
  %sr = call fastcc i64 @archx_cmp_i64_f64(i64 %nv, double %f)
  ret i64 %sr
heap:
  %bits = bitcast double %f to i64
  %absb = and i64 %bits, 9223372036854775807
  %isinf = icmp eq i64 %absb, 9218868437227405312
  br i1 %isinf, label %inffield, label %heap_go
inffield:
  %fneg = icmp slt i64 %bits, 0
  %ri = select i1 %fneg, i64 1, i64 -1
  ret i64 %ri
heap_go:
  %ln = load i64, ptr %nh, align 8
  %nneg = icmp slt i64 %ln, 0
  %an0 = call i64 @llvm.abs.i64(i64 %ln, i1 false)
  %fzero = icmp eq i64 %absb, 0
  br i1 %fzero, label %fzero_case, label %signs
fzero_case:
  %nzero = icmp eq i64 %an0, 0
  br i1 %nzero, label %ret0, label %fzero_ret
fzero_ret:
  %zr = select i1 %nneg, i64 -1, i64 1
  ret i64 %zr
signs:
  %fneg2 = icmp slt i64 %bits, 0
  %sdiff = xor i1 %nneg, %fneg2
  br i1 %sdiff, label %by_sign, label %same_sign
by_sign:
  %byr = select i1 %nneg, i64 -1, i64 1
  ret i64 %byr
same_sign:
  %exp_field = lshr i64 %absb, 52
  %exp_i = and i64 %exp_field, 2047
  %issub = icmp eq i64 %exp_i, 0
  br i1 %issub, label %mag_n_gt, label %normal
normal:
  %frac_mask = and i64 %absb, 4503599627370495
  %m = or i64 %frac_mask, 4503599627370496
  %exp2_0 = sub i64 %exp_i, 1075
  %exp2neg = icmp slt i64 %exp2_0, 0
  br i1 %exp2neg, label %mag_n_gt, label %cmp_bits
cmp_bits:
  %lfb = add i64 %exp2_0, 53
  %top_idx = sub i64 %an0, 1
  %top_addr = getelementptr i64, ptr %nh, i64 %an0
  %top = load i64, ptr %top_addr, align 8
  %lz = call i64 @llvm.ctlz.i64(i64 %top, i1 false)
  %ntop = sub i64 64, %lz
  %shiftbits = mul i64 %top_idx, 64
  %lnbits = add i64 %shiftbits, %ntop
  %bgt = icmp sgt i64 %lnbits, %lfb
  br i1 %bgt, label %mag_n_gt, label %chk_blt
chk_blt:
  %blt = icmp slt i64 %lnbits, %lfb
  br i1 %blt, label %mag_n_lt, label %build_f_limbs
build_f_limbs:
  %fbuf = alloca [17 x i64], align 8
  call void @llvm.memset.p0.i64(ptr align 8 %fbuf, i8 0, i64 136, i1 false)
  %word = lshr i64 %exp2_0, 6
  %off = and i64 %exp2_0, 63
  %fbase = getelementptr i64, ptr %fbuf, i64 %word
  %mlo = shl i64 %m, %off
  store i64 %mlo, ptr %fbase, align 8
  %offnz = icmp ne i64 %off, 0
  br i1 %offnz, label %spill, label %cmp_limbs
spill:
  %inv = sub i64 64, %off
  %mhi = lshr i64 %m, %inv
  %next_word = add i64 %word, 1
  %nextp = getelementptr i64, ptr %fbuf, i64 %next_word
  store i64 %mhi, ptr %nextp, align 8
  br label %cmp_limbs
cmp_limbs:
  %i = alloca i64, align 8
  store i64 %an0, ptr %i, align 8
  br label %cloop
cloop:
  %iv = load i64, ptr %i, align 8
  %cont = icmp sgt i64 %iv, 0
  br i1 %cont, label %cbody, label %ret0
cbody:
  %im1 = sub i64 %iv, 1
  store i64 %im1, ptr %i, align 8
  %nlimbi = add i64 %im1, 1
  %nptr = getelementptr i64, ptr %nh, i64 %nlimbi
  %nlimb = load i64, ptr %nptr, align 8
  %fptr = getelementptr i64, ptr %fbuf, i64 %im1
  %flimb = load i64, ptr %fptr, align 8
  %ugt = icmp ugt i64 %nlimb, %flimb
  br i1 %ugt, label %mag_n_gt, label %clt
clt:
  %ult = icmp ult i64 %nlimb, %flimb
  br i1 %ult, label %mag_n_lt, label %cloop
mag_n_gt:
  %rgt = select i1 %nneg, i64 -1, i64 1
  ret i64 %rgt
mag_n_lt:
  %rlt = select i1 %nneg, i64 1, i64 -1
  ret i64 %rlt
ret2:
  ret i64 2
ret0:
  ret i64 0
}


declare { i64, i1 } @llvm.uadd.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.usub.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare i64 @llvm.abs.i64(i64, i1 immarg) nounwind readnone speculatable willreturn
declare i64 @llvm.ctlz.i64(i64, i1 immarg) nounwind readnone speculatable willreturn
declare double @llvm.fabs.f64(double) nounwind readnone speculatable willreturn
@.err.key = private unnamed_addr constant [58 x i8] c"archx runtime panic: KeyError: key not found in dict/set\0A\00", align 1

define private void @archx_key_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.key)
  call void @exit(i32 101)
  unreachable
}

@.fmt.lbrace = private unnamed_addr constant [2 x i8] c"{\00", align 1
@.fmt.rbrace = private unnamed_addr constant [2 x i8] c"}\00", align 1
@.fmt.colon = private unnamed_addr constant [3 x i8] c": \00", align 1
@.fmt.nl = private unnamed_addr constant [2 x i8] c"\0A\00", align 1
declare i32 @llvm.cttz.i32(i32, i1 immarg) nounwind readnone speculatable

!llvm.module.flags = !{!0, !1, !2, !3}
!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}

!archx.proofs = !{!4, !5, !6, !7, !8, !9, !10, !11, !12, !13, !14, !15, !16, !17, !18, !19, !20, !21, !22, !23, !24, !25, !26, !27, !28, !29, !30, !31, !32, !33, !34, !35, !36, !37, !38, !39, !40, !41, !42, !43, !44, !45, !46, !47, !48, !49, !50, !51, !52, !53, !54, !55, !56, !57, !58, !59, !60, !61, !62, !63, !64, !65, !66, !67, !68, !69, !70, !71, !72}
!4 = !{!"function", !"archx_fn_19_collections_dynamic_21_count_words_in_region", !"value", !"%t40", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"25", !"detail", !"foreach index is guarded by `index < len(iterable)` with length <= MAX_ARRAY_LEN (2^47); index + 1 fits i64"}
!5 = !{!"function", !"archx_fn_19_collections_dynamic_21_count_words_in_region", !"value", !"%t72", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"31", !"detail", !"container iteration index is guarded by `index < len` with len <= MAX_ARRAY_LEN (2^47); index + 1 is non-negative and fits i64"}
!6 = !{!"function", !"main", !"value", !"%t0", !"kind", !"aligned", !"site", !"allocation", !"line", !"37", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!7 = !{!"function", !"main", !"value", !"%t0", !"kind", !"noalias", !"site", !"allocation", !"line", !"37", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!8 = !{!"function", !"main", !"value", !"%t0", !"kind", !"nonnull", !"site", !"allocation", !"line", !"37", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!9 = !{!"function", !"main", !"value", !"%t21", !"kind", !"aligned", !"site", !"allocation", !"line", !"40", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!10 = !{!"function", !"main", !"value", !"%t21", !"kind", !"noalias", !"site", !"allocation", !"line", !"40", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!11 = !{!"function", !"main", !"value", !"%t21", !"kind", !"nonnull", !"site", !"allocation", !"line", !"40", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!12 = !{!"function", !"main", !"value", !"%t41", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"40", !"detail", !"set-constructor loop index is guarded by i < len and len <= MAX_ARRAY_LEN (2^47); i + 1 is non-negative and fits i64"}
!13 = !{!"function", !"main", !"value", !"%t75", !"kind", !"aligned", !"site", !"stack-promote", !"line", !"46", !"detail", !"non-escaping list[int] with constant count 6 (48 bytes <= 4096) is promoted to an align-16 stack alloca; negative region-marker capacity prevents free/realloc of stack storage"}
!14 = !{!"function", !"main", !"value", !"%t98", !"kind", !"aligned", !"site", !"allocation", !"line", !"47", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!15 = !{!"function", !"main", !"value", !"%t98", !"kind", !"noalias", !"site", !"allocation", !"line", !"47", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!16 = !{!"function", !"main", !"value", !"%t98", !"kind", !"nonnull", !"site", !"allocation", !"line", !"47", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!17 = !{!"function", !"main", !"value", !"%t119", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"47", !"detail", !"list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64"}
!18 = !{!"function", !"main", !"value", !"%t141", !"kind", !"aligned", !"site", !"allocation", !"line", !"48", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!19 = !{!"function", !"main", !"value", !"%t141", !"kind", !"noalias", !"site", !"allocation", !"line", !"48", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!20 = !{!"function", !"main", !"value", !"%t141", !"kind", !"nonnull", !"site", !"allocation", !"line", !"48", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!21 = !{!"function", !"main", !"value", !"%t154", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"48", !"detail", !"slice copy loop index is guarded by i < cnt and cnt is derived from a live array length <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!22 = !{!"function", !"main", !"value", !"%t171", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"48", !"detail", !"list print loop index is guarded by pi < len and live list lengths are <= MAX_ARRAY_LEN (2^47); pi + 1 fits i64"}
!23 = !{!"function", !"main", !"value", !"%t195", !"kind", !"aligned", !"site", !"allocation", !"line", !"53", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!24 = !{!"function", !"main", !"value", !"%t195", !"kind", !"noalias", !"site", !"allocation", !"line", !"53", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!25 = !{!"function", !"main", !"value", !"%t195", !"kind", !"nonnull", !"site", !"allocation", !"line", !"53", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!26 = !{!"function", !"main", !"value", !"%t204", !"kind", !"aligned", !"site", !"allocation", !"line", !"53", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!27 = !{!"function", !"main", !"value", !"%t204", !"kind", !"noalias", !"site", !"allocation", !"line", !"53", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!28 = !{!"function", !"main", !"value", !"%t204", !"kind", !"nonnull", !"site", !"allocation", !"line", !"53", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!29 = !{!"function", !"main", !"value", !"%t256", !"kind", !"range", !"site", !"arithmetic", !"line", !"54", !"detail", !"ArchxVec capacity is in [-MAX_ARRAY_LEN, MAX_ARRAY_LEN]; negating a region marker or heap capacity fits i64"}
!30 = !{!"function", !"main", !"value", !"%t267", !"kind", !"aligned", !"site", !"allocation", !"line", !"54", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!31 = !{!"function", !"main", !"value", !"%t267", !"kind", !"noalias", !"site", !"allocation", !"line", !"54", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!32 = !{!"function", !"main", !"value", !"%t267", !"kind", !"nonnull", !"site", !"allocation", !"line", !"54", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!33 = !{!"function", !"main", !"value", !"%t275", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"54", !"detail", !"live ArchxVec length is bounded by MAX_ARRAY_LEN (2^47); len + 1 is non-negative and fits i64"}
!34 = !{!"function", !"main", !"value", !"%t441", !"kind", !"aligned", !"site", !"allocation", !"line", !"62", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!35 = !{!"function", !"main", !"value", !"%t441", !"kind", !"noalias", !"site", !"allocation", !"line", !"62", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!36 = !{!"function", !"main", !"value", !"%t441", !"kind", !"nonnull", !"site", !"allocation", !"line", !"62", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!37 = !{!"function", !"main", !"value", !"%t449", !"kind", !"aligned", !"site", !"allocation", !"line", !"62", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!38 = !{!"function", !"main", !"value", !"%t449", !"kind", !"noalias", !"site", !"allocation", !"line", !"62", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!39 = !{!"function", !"main", !"value", !"%t449", !"kind", !"nonnull", !"site", !"allocation", !"line", !"62", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!40 = !{!"function", !"archx_dict_drop_s_i", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!41 = !{!"function", !"archx_vec_drop_s", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!42 = !{!"function", !"archx_dict_drop_s_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!43 = !{!"function", !"archx_vec_drop_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!44 = !{!"function", !"archx_dict_drop_y_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!45 = !{!"function", !"archx_set_drop_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!46 = !{!"function", !"archx_vec_clone_y", !"value", !"%t5", !"kind", !"aligned", !"site", !"allocation", !"line", !"", !"detail", !"malloc allocations are 16-byte aligned at the Archx ABI boundary (declared align 16)"}
!47 = !{!"function", !"archx_vec_clone_y", !"value", !"%t5", !"kind", !"noalias", !"site", !"allocation", !"line", !"", !"detail", !"the malloc declaration carries noalias: a fresh allocation does not alias any other live object"}
!48 = !{!"function", !"archx_vec_clone_y", !"value", !"%t5", !"kind", !"nonnull", !"site", !"allocation", !"line", !"", !"detail", !"the null-check branch (`ptr != null`) dominates this block; ptr is nonnull"}
!49 = !{!"function", !"archx_vec_clone_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"ownership helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!50 = !{!"function", !"archx_dict_clone_y_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!51 = !{!"function", !"archx_set_clone_y", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"loop-step", !"line", !"", !"detail", !"dict helper loop index is guarded by i < len <= MAX_ARRAY_LEN (2^47); i + 1 fits i64"}
!52 = !{!"function", !"archx_region_alloc_slow", !"value", !"%tot", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (body_sz <= i64::MAX - 16) dominates body_sz + 16"}
!53 = !{!"function", !"archx_region_alloc", !"value", !"%a1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"region allocator overflow guard (sz <= i64::MAX - 15) dominates sz + 15"}
!54 = !{!"function", !"archx_str_eq", !"value", !"%rem", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"long-string branch proves len > 12 and len <= 2^32-1; len - 4 is non-negative and fits i64"}
!55 = !{!"function", !"archx_str_print", !"value", !"%bnext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"string print loop index bi < 32-bit string length len <= 2^32-1; bi + 1 fits i64"}
!56 = !{!"function", !"archx_str_concat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"32-bit masked string lengths <= 2^32-1; alen + blen <= 2^33-2 fits signed i64"}
!57 = !{!"function", !"archx_str_concat", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_concat: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!58 = !{!"function", !"archx_str_from_slice", !"value", !"%pref_sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_from_slice: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!59 = !{!"function", !"archx_fmt_float_buf", !"value", !"%iv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!60 = !{!"function", !"archx_fmt_float_buf", !"value", !"%dv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!61 = !{!"function", !"archx_fmt_float_buf", !"value", !"%kv1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!62 = !{!"function", !"archx_fmt_float_buf", !"value", !"%adn1", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!63 = !{!"function", !"archx_fmt_float_buf", !"value", !"%adn2", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"float-format scratch counters are bounded by the fixed 80-byte buffer and digit counts; increments fit i64"}
!64 = !{!"function", !"archx_str_byte_at", !"value", !"%sh", !"kind", !"range", !"site", !"runtime", !"line", !"", !"detail", !"archx_str_byte_at: zero-extended small prefix/byte shifted left 32 fits u64/i64"}
!65 = !{!"function", !"archx_str_repeat", !"value", !"%tot", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot"}
!66 = !{!"function", !"archx_str_repeat", !"value", !"%off", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot"}
!67 = !{!"function", !"archx_str_repeat", !"value", !"%knext", !"kind", !"no-overflow", !"site", !"runtime", !"line", !"", !"detail", !"length cap check bounds n*slen <= 2^31-1; copy loop k < n <= 2^31 and byte offsets stay within tot"}
!68 = !{!"function", !"archx_str_slice", !"value", !"%inext", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"slice copy loop index i < cnt <= MAX_STR_LEN (2^31-1); i + 1 fits i64"}
!69 = !{!"function", !"archx_dict_grow", !"value", !"%i_next", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"dict rehash loop index i < dense length; live container lengths <= MAX_ARRAY_LEN (2^47)"}
!70 = !{!"function", !"archx_any_print", !"value", !"%ti_next", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"tuple print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64"}
!71 = !{!"function", !"archx_any_print", !"value", !"%li_next", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"container print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64"}
!72 = !{!"function", !"archx_any_print", !"value", !"%di_next", !"kind", !"loop-bound", !"site", !"runtime", !"line", !"", !"detail", !"container print loop index guarded by i < len <= MAX_ARRAY_LEN (2^47); +1 fits i64"}
