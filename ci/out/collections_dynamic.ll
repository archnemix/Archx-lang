; Archx LLVM IR module
source_filename = "collections_dynamic.archx.lang"
; archx.dialect=native version=1 source=directive

%ArchxVec = type { i64, i64, ptr }
%ArchxStr = type { i64, i64 }
%ArchxDictHdr = type { i64, i64, i64, ptr, ptr, ptr, ptr, i64 }
%ArchxAny = type { i64, i64, i64 }
%ArchxRegion = type { ptr, ptr, ptr, ptr }

@.fmt.str = private unnamed_addr constant [4 x i8] c"%s\0A\00", align 1
@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.true = private unnamed_addr constant [5 x i8] c"true\00", align 1
@.str.false = private unnamed_addr constant [6 x i8] c"false\00", align 1
@.fmt.str.repr = private unnamed_addr constant [3 x i8] c"%s\00", align 1
@.fmt.int.elem = private unnamed_addr constant [5 x i8] c"%lld\00", align 1
@.fmt.str.elem = private unnamed_addr constant [3 x i8] c"%s\00", align 1
@.str.none = private unnamed_addr constant [5 x i8] c"None\00", align 1
@.fmt.lbrack = private unnamed_addr constant [2 x i8] c"[\00", align 1
@.fmt.sep = private unnamed_addr constant [3 x i8] c", \00", align 1
@.fmt.rbrack = private unnamed_addr constant [3 x i8] c"]\0A\00", align 1
@.fmt.rbrack.inline = private unnamed_addr constant [2 x i8] c"]\00", align 1
@.fmt.g15 = private unnamed_addr constant [6 x i8] c"%.15g\00", align 1
@.fmt.g16 = private unnamed_addr constant [6 x i8] c"%.16g\00", align 1
@.fmt.g17 = private unnamed_addr constant [6 x i8] c"%.17g\00", align 1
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
  %t42 = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %t41)
  %t43 = extractvalue %ArchxStr %t42, 0
  %t44 = extractvalue %ArchxStr %t42, 1
  %t45 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t43, 1
  %t46 = insertvalue %ArchxAny %t45, i64 %t44, 2
  ret %ArchxAny %t46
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
  %t40 = add nsw i64 %t39, 1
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
  %t72 = add nuw nsw i64 %t71, 1
  store i64 %t72, ptr %foritems.idx.48, align 8
  br label %foritems.cond.14
foritems.end.17:
  %t73 = load i64, ptr %var.total.41, align 8
  %t74 = load %ArchxStr, ptr %var.w.5, align 8
  call fastcc void @archx_str_drop(%ArchxStr %t74)
  %t75 = load i64, ptr %var.freq.1, align 8
  call fastcc void @archx_dict_drop_s_i(i64 %t75)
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
  %print.idx.112 = alloca i64, align 8
  %vslice.i.147 = alloca i64, align 8
  %vslice.cur.148 = alloca i64, align 8
  %print.idx.164 = alloca i64, align 8
  %var.hello.233 = alloca i64, align 8
  %any.spec.288 = alloca %ArchxAny, align 8
  %var.name.377 = alloca %ArchxAny, align 8
  %any.spec.396 = alloca %ArchxAny, align 8
  %t0 = call noalias align 16 ptr @malloc(i64 112)
  %t1 = icmp eq ptr %t0, null
  br i1 %t1, label %alloc.oom.1, label %alloc.ok.0
alloc.oom.1:
  call void @archx_oom_fail()
  unreachable
alloc.ok.0:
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
  %t21 = call noalias align 16 ptr @malloc(i64 48)
  %t22 = icmp eq ptr %t21, null
  br i1 %t22, label %alloc.oom.3, label %alloc.ok.2
alloc.oom.3:
  call void @archx_oom_fail()
  unreachable
alloc.ok.2:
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
  %t41 = add nuw nsw i64 %t36, 1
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
  %t74 = call noalias align 16 ptr @malloc(i64 48)
  %t75 = icmp eq ptr %t74, null
  br i1 %t75, label %alloc.oom.16, label %alloc.ok.15
alloc.oom.16:
  call void @archx_oom_fail()
  unreachable
alloc.ok.15:
  %t76 = getelementptr inbounds i64, ptr %t74, i64 0
  store i64 10, ptr %t76, align 8
  %t77 = getelementptr inbounds i64, ptr %t74, i64 1
  store i64 20, ptr %t77, align 8
  %t78 = getelementptr inbounds i64, ptr %t74, i64 2
  store i64 30, ptr %t78, align 8
  %t79 = getelementptr inbounds i64, ptr %t74, i64 3
  store i64 40, ptr %t79, align 8
  %t80 = getelementptr inbounds i64, ptr %t74, i64 4
  store i64 50, ptr %t80, align 8
  %t81 = getelementptr inbounds i64, ptr %t74, i64 5
  store i64 60, ptr %t81, align 8
  %t82 = insertvalue %ArchxVec poison, i64 6, 0
  %t83 = insertvalue %ArchxVec %t82, i64 6, 1
  %t84 = insertvalue %ArchxVec %t83, ptr %t74, 2
  %t85 = extractvalue %ArchxVec %t84, 2
  %t86 = ptrtoint ptr @.str.2 to i64
  %t87 = insertvalue %ArchxStr poison, i64 7234022818336210957, 0
  %t88 = insertvalue %ArchxStr %t87, i64 %t86, 1
  %t89 = extractvalue %ArchxVec %t84, 0
  %t90 = extractvalue %ArchxVec %t84, 2
  %t91 = call fastcc { i64, i64 } @archx_slice_bounds(i64 %t89, i64 1, i1 true, i64 5, i1 true, i64 1)
  %t92 = extractvalue { i64, i64 } %t91, 0
  %t93 = extractvalue { i64, i64 } %t91, 1
  %t94 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t93, i64 8)
  %t95 = extractvalue { i64, i1 } %t94, 0
  %t96 = extractvalue { i64, i1 } %t94, 1
  br i1 %t96, label %mul.oom.17, label %mul.ok.18
mul.oom.17:
  call void @archx_oom_fail()
  unreachable
mul.ok.18:
  %t97 = icmp eq i64 %t95, 0
  %t98 = select i1 %t97, i64 1, i64 %t95
  %t99 = call noalias align 16 ptr @malloc(i64 %t98)
  %t100 = icmp eq ptr %t99, null
  br i1 %t100, label %alloc.oom.20, label %alloc.ok.19
alloc.oom.20:
  call void @archx_oom_fail()
  unreachable
alloc.ok.19:
  %t101 = icmp eq i64 %t93, 0
  %t102 = select i1 %t101, i64 1, i64 %t93
  %t103 = icmp sgt i64 %t93, 0
  br i1 %t103, label %vslice.copy.21, label %vslice.done.22
vslice.copy.21:
  %t104 = getelementptr inbounds i64, ptr %t90, i64 %t92
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %t99, ptr nonnull align 1 %t104, i64 %t98, i1 false)
  br label %vslice.done.22
vslice.done.22:
  %t105 = insertvalue %ArchxVec poison, i64 %t93, 0
  %t106 = insertvalue %ArchxVec %t105, i64 %t102, 1
  %t107 = insertvalue %ArchxVec %t106, ptr %t99, 2
  call fastcc void @archx_str_print(%ArchxStr %t88, i1 false)
  %t108 = call i32 @putchar(i32 32)
  %t109 = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)
  %t110 = extractvalue %ArchxVec %t107, 0
  %t111 = extractvalue %ArchxVec %t107, 2
  store i64 0, ptr %print.idx.112, align 8
  br label %print.cond.23
print.cond.23:
  %t113 = load i64, ptr %print.idx.112, align 8
  %t114 = icmp slt i64 %t113, %t110
  br i1 %t114, label %print.body.24, label %print.end.27
print.body.24:
  %t115 = icmp sgt i64 %t113, 0
  br i1 %t115, label %print.sep.25, label %print.elem.26
print.sep.25:
  %t116 = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %print.elem.26
print.elem.26:
  %t117 = getelementptr inbounds i64, ptr %t111, i64 %t113
  %t118 = load i64, ptr %t117, align 8
  %t119 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t118)
  %t120 = add nsw i64 %t113, 1
  store i64 %t120, ptr %print.idx.112, align 8
  br label %print.cond.23
print.end.27:
  %t121 = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack.inline)
  %t122 = call i32 @putchar(i32 10)
  %t123 = extractvalue %ArchxVec %t107, 1
  %t124 = icmp sgt i64 %t123, 0
  br i1 %t124, label %drop.vec.free.28, label %drop.vec.done.29
drop.vec.free.28:
  %t125 = extractvalue %ArchxVec %t107, 2
  call void @free(ptr %t125)
  br label %drop.vec.done.29
drop.vec.done.29:
  %t126 = ptrtoint ptr @.str.3 to i64
  %t127 = insertvalue %ArchxStr poison, i64 7311142585383256078, 0
  %t128 = insertvalue %ArchxStr %t127, i64 %t126, 1
  %t129 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 2)
  %t130 = extractvalue { i64, i1 } %t129, 0
  %t131 = extractvalue { i64, i1 } %t129, 1
  br i1 %t131, label %overflow.neg.30, label %overflow.ok.31
overflow.neg.30:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.31:
  %t132 = extractvalue %ArchxVec %t84, 0
  %t133 = extractvalue %ArchxVec %t84, 2
  %t134 = call fastcc { i64, i64 } @archx_slice_bounds(i64 %t132, i64 0, i1 false, i64 0, i1 false, i64 %t130)
  %t135 = extractvalue { i64, i64 } %t134, 0
  %t136 = extractvalue { i64, i64 } %t134, 1
  %t137 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %t136, i64 8)
  %t138 = extractvalue { i64, i1 } %t137, 0
  %t139 = extractvalue { i64, i1 } %t137, 1
  br i1 %t139, label %mul.oom.32, label %mul.ok.33
mul.oom.32:
  call void @archx_oom_fail()
  unreachable
mul.ok.33:
  %t140 = icmp eq i64 %t138, 0
  %t141 = select i1 %t140, i64 1, i64 %t138
  %t142 = call noalias align 16 ptr @malloc(i64 %t141)
  %t143 = icmp eq ptr %t142, null
  br i1 %t143, label %alloc.oom.35, label %alloc.ok.34
alloc.oom.35:
  call void @archx_oom_fail()
  unreachable
alloc.ok.34:
  %t144 = icmp eq i64 %t136, 0
  %t145 = select i1 %t144, i64 1, i64 %t136
  %t146 = icmp sgt i64 %t136, 0
  br i1 %t146, label %vslice.copy.36, label %vslice.done.37
vslice.copy.36:
  store i64 0, ptr %vslice.i.147, align 8
  store i64 %t135, ptr %vslice.cur.148, align 8
  br label %vslice.cond.38
vslice.cond.38:
  %t149 = load i64, ptr %vslice.i.147, align 8
  %t150 = icmp slt i64 %t149, %t136
  br i1 %t150, label %vslice.body.39, label %vslice.done.37
vslice.body.39:
  %t151 = load i64, ptr %vslice.cur.148, align 8
  %t152 = getelementptr inbounds i64, ptr %t133, i64 %t151
  %t153 = load i64, ptr %t152, align 8
  %t154 = getelementptr inbounds i64, ptr %t142, i64 %t149
  store i64 %t153, ptr %t154, align 8
  %t155 = add nuw nsw i64 %t149, 1
  %t156 = add i64 %t151, %t130
  store i64 %t155, ptr %vslice.i.147, align 8
  store i64 %t156, ptr %vslice.cur.148, align 8
  br label %vslice.cond.38
vslice.done.37:
  %t157 = insertvalue %ArchxVec poison, i64 %t136, 0
  %t158 = insertvalue %ArchxVec %t157, i64 %t145, 1
  %t159 = insertvalue %ArchxVec %t158, ptr %t142, 2
  call fastcc void @archx_str_print(%ArchxStr %t128, i1 false)
  %t160 = call i32 @putchar(i32 32)
  %t161 = call i32 (ptr, ...) @printf(ptr @.fmt.lbrack)
  %t162 = extractvalue %ArchxVec %t159, 0
  %t163 = extractvalue %ArchxVec %t159, 2
  store i64 0, ptr %print.idx.164, align 8
  br label %print.cond.40
print.cond.40:
  %t165 = load i64, ptr %print.idx.164, align 8
  %t166 = icmp slt i64 %t165, %t162
  br i1 %t166, label %print.body.41, label %print.end.44
print.body.41:
  %t167 = icmp sgt i64 %t165, 0
  br i1 %t167, label %print.sep.42, label %print.elem.43
print.sep.42:
  %t168 = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %print.elem.43
print.elem.43:
  %t169 = getelementptr inbounds i64, ptr %t163, i64 %t165
  %t170 = load i64, ptr %t169, align 8
  %t171 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t170)
  %t172 = add nsw i64 %t165, 1
  store i64 %t172, ptr %print.idx.164, align 8
  br label %print.cond.40
print.end.44:
  %t173 = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack.inline)
  %t174 = call i32 @putchar(i32 10)
  %t175 = extractvalue %ArchxVec %t159, 1
  %t176 = icmp sgt i64 %t175, 0
  br i1 %t176, label %drop.vec.free.45, label %drop.vec.done.46
drop.vec.free.45:
  %t177 = extractvalue %ArchxVec %t159, 2
  call void @free(ptr %t177)
  br label %drop.vec.done.46
drop.vec.done.46:
  %t178 = call fastcc %ArchxStr @archx_str_slice(%ArchxStr { i64 7521981426137301004, i64 3471773034270305656 }, i64 0, i1 false, i64 5, i1 true, i64 1, ptr null)
  %t179 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 6)
  %t180 = extractvalue { i64, i1 } %t179, 0
  %t181 = extractvalue { i64, i1 } %t179, 1
  br i1 %t181, label %overflow.neg.47, label %overflow.ok.48
overflow.neg.47:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.48:
  %t182 = call fastcc %ArchxStr @archx_str_slice(%ArchxStr { i64 7521981426137301004, i64 3471773034270305656 }, i64 %t180, i1 true, i64 0, i1 false, i64 1, ptr null)
  call fastcc void @archx_str_print(%ArchxStr { i64 7378429389878329351, i64 3831913 }, i1 false)
  %t183 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr %t178, i1 false)
  %t184 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 8318823019187273736, i64 980316009 }, i1 false)
  %t185 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr %t182, i1 false)
  %t186 = call i32 @putchar(i32 10)
  call fastcc void @archx_str_drop(%ArchxStr %t182)
  call fastcc void @archx_str_drop(%ArchxStr %t178)
  %t187 = extractvalue %ArchxStr { i64 7521981426137300997, i64 120 }, 0
  %t188 = extractvalue %ArchxStr { i64 7521981426137300997, i64 120 }, 1
  %t189 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t187, 1
  %t190 = insertvalue %ArchxAny %t189, i64 %t188, 2
  %t191 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 18, 1
  %t192 = extractvalue %ArchxStr { i64 7018690058811080709, i64 108 }, 0
  %t193 = extractvalue %ArchxStr { i64 7018690058811080709, i64 108 }, 1
  %t194 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t192, 1
  %t195 = insertvalue %ArchxAny %t194, i64 %t193, 2
  %t196 = call noalias align 16 ptr @malloc(i64 72)
  %t197 = icmp eq ptr %t196, null
  br i1 %t197, label %alloc.oom.50, label %alloc.ok.49
alloc.oom.50:
  call void @archx_oom_fail()
  unreachable
alloc.ok.49:
  %t198 = getelementptr inbounds %ArchxAny, ptr %t196, i64 0
  store %ArchxAny %t190, ptr %t198, align 8
  %t199 = getelementptr inbounds %ArchxAny, ptr %t196, i64 1
  store %ArchxAny %t191, ptr %t199, align 8
  %t200 = getelementptr inbounds %ArchxAny, ptr %t196, i64 2
  store %ArchxAny %t195, ptr %t200, align 8
  %t201 = insertvalue %ArchxVec poison, i64 3, 0
  %t202 = insertvalue %ArchxVec %t201, i64 3, 1
  %t203 = insertvalue %ArchxVec %t202, ptr %t196, 2
  %t204 = call fastcc i64 @archx_dict_new(i64 103079219201, ptr null)
  %t205 = call noalias align 16 ptr @malloc(i64 24)
  %t206 = icmp eq ptr %t205, null
  br i1 %t206, label %alloc.oom.52, label %alloc.ok.51
alloc.oom.52:
  call void @archx_oom_fail()
  unreachable
alloc.ok.51:
  store %ArchxVec %t203, ptr %t205, align 8
  %t207 = ptrtoint ptr %t205 to i64
  %t208 = or i64 %t207, 1
  %t209 = insertvalue %ArchxAny { i64 5, i64 0, i64 0 }, i64 %t208, 1
  %t210 = call fastcc { i64, i1 } @archx_dict_upsert_str(i64 %t204, %ArchxStr { i64 7022344801102069764, i64 0 })
  %t211 = extractvalue { i64, i1 } %t210, 0
  %t212 = extractvalue { i64, i1 } %t210, 1
  %t213 = and i64 %t204, -4
  %t214 = inttoptr i64 %t213 to ptr
  %t215 = getelementptr inbounds %ArchxDictHdr, ptr %t214, i32 0, i32 6
  %t216 = load ptr, ptr %t215, align 8
  %t217 = getelementptr inbounds %ArchxAny, ptr %t216, i64 %t211
  br i1 %t212, label %dlit.dropold.53, label %dlit.store.54
dlit.dropold.53:
  %t218 = load %ArchxAny, ptr %t217, align 8
  %t219 = extractvalue %ArchxAny %t218, 0
  %t220 = icmp ugt i64 %t219, 3
  br i1 %t220, label %any.drop.heap.55, label %any.drop.done.56
any.drop.heap.55:
  call fastcc void @archx_any_drop(%ArchxAny %t218)
  br label %any.drop.done.56
any.drop.done.56:
  br label %dlit.store.54
dlit.store.54:
  store %ArchxAny %t209, ptr %t217, align 8
  %t221 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 18, 1
  %t222 = call fastcc { i64, i1 } @archx_dict_upsert_str(i64 %t204, %ArchxStr { i64 28542638957264899, i64 0 })
  %t223 = extractvalue { i64, i1 } %t222, 0
  %t224 = extractvalue { i64, i1 } %t222, 1
  %t225 = and i64 %t204, -4
  %t226 = inttoptr i64 %t225 to ptr
  %t227 = getelementptr inbounds %ArchxDictHdr, ptr %t226, i32 0, i32 6
  %t228 = load ptr, ptr %t227, align 8
  %t229 = getelementptr inbounds %ArchxAny, ptr %t228, i64 %t223
  br i1 %t224, label %dlit.dropold.57, label %dlit.store.58
dlit.dropold.57:
  %t230 = load %ArchxAny, ptr %t229, align 8
  %t231 = extractvalue %ArchxAny %t230, 0
  %t232 = icmp ugt i64 %t231, 3
  br i1 %t232, label %any.drop.heap.59, label %any.drop.done.60
any.drop.heap.59:
  call fastcc void @archx_any_drop(%ArchxAny %t230)
  br label %any.drop.done.60
any.drop.done.60:
  br label %dlit.store.58
dlit.store.58:
  store %ArchxAny %t221, ptr %t229, align 8
  store i64 %t204, ptr %var.hello.233, align 8
  %t234 = load i64, ptr %var.hello.233, align 8
  %t235 = call fastcc i64 @archx_dict_lookup_str(i64 %t234, %ArchxStr { i64 7022344801102069764, i64 0 })
  %t236 = icmp sge i64 %t235, 0
  br i1 %t236, label %dm.ok.61, label %dm.miss.62
dm.miss.62:
  call void @archx_key_fail()
  unreachable
dm.ok.61:
  %t238 = and i64 %t234, -4
  %t239 = inttoptr i64 %t238 to ptr
  %t240 = getelementptr inbounds %ArchxDictHdr, ptr %t239, i32 0, i32 6
  %t241 = load ptr, ptr %t240, align 8
  %t242 = getelementptr inbounds %ArchxAny, ptr %t241, i64 %t235
  %t237 = load %ArchxAny, ptr %t242, align 8
  %t243 = extractvalue %ArchxAny %t237, 0
  %t244 = extractvalue %ArchxAny %t237, 1
  %t245 = icmp eq i64 %t243, 5
  br i1 %t245, label %any.guard.ok.63, label %any.guard.fail.64
any.guard.fail.64:
  call void @archx_type_fail(ptr @.str.4)
  unreachable
any.guard.ok.63:
  %t246 = extractvalue %ArchxStr { i64 7598805596355166214, i64 25974 }, 0
  %t247 = extractvalue %ArchxStr { i64 7598805596355166214, i64 25974 }, 1
  %t248 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t246, 1
  %t249 = insertvalue %ArchxAny %t248, i64 %t247, 2
  %t250 = and i64 %t244, -4
  %t251 = inttoptr i64 %t250 to ptr
  %t252 = load %ArchxVec, ptr %t251, align 8
  %t253 = extractvalue %ArchxVec %t252, 0
  %t254 = extractvalue %ArchxVec %t252, 1
  %t255 = extractvalue %ArchxVec %t252, 2
  %t256 = icmp slt i64 %t254, 0
  %t257 = sub nsw i64 0, %t254
  %t258 = select i1 %t256, i64 %t257, i64 %t254
  %t259 = icmp sge i64 %t253, %t258
  br i1 %t259, label %aapp.grow.65, label %aapp.keep.67
aapp.keep.67:
  br label %aapp.store.66
aapp.grow.65:
  %t260 = icmp eq i64 %t258, 0
  %t261 = shl i64 %t258, 1
  %t262 = select i1 %t260, i64 4, i64 %t261
  %t263 = mul nuw nsw i64 %t262, 24
  %t264 = icmp eq i64 %t263, 0
  %t265 = select i1 %t264, i64 1, i64 %t263
  %t266 = call noalias align 16 ptr @malloc(i64 %t265)
  %t267 = icmp eq ptr %t266, null
  br i1 %t267, label %alloc.oom.69, label %alloc.ok.68
alloc.oom.69:
  call void @archx_oom_fail()
  unreachable
alloc.ok.68:
  %t268 = icmp sgt i64 %t253, 0
  br i1 %t268, label %aapp.cp.70, label %aapp.fr.71
aapp.cp.70:
  %t269 = mul i64 %t253, 24
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 8 %t266, ptr nonnull align 8 %t255, i64 %t269, i1 false)
  br label %aapp.fr.71
aapp.fr.71:
  %t270 = icmp sgt i64 %t254, 0
  br i1 %t270, label %aapp.dofr.73, label %aapp.gdone.72
aapp.dofr.73:
  call void @free(ptr %t255)
  br label %aapp.gdone.72
aapp.gdone.72:
  br label %aapp.store.66
aapp.store.66:
  %t271 = phi ptr [ %t255, %aapp.keep.67 ], [ %t266, %aapp.gdone.72 ]
  %t272 = phi i64 [ %t254, %aapp.keep.67 ], [ %t262, %aapp.gdone.72 ]
  %t273 = getelementptr inbounds %ArchxAny, ptr %t271, i64 %t253
  store %ArchxAny %t249, ptr %t273, align 8
  %t274 = add nuw nsw i64 %t253, 1
  %t275 = insertvalue %ArchxVec poison, i64 %t274, 0
  %t276 = insertvalue %ArchxVec %t275, i64 %t272, 1
  %t277 = insertvalue %ArchxVec %t276, ptr %t271, 2
  store %ArchxVec %t277, ptr %t251, align 8
  %t278 = load i64, ptr %var.hello.233, align 8
  %t279 = call fastcc i64 @archx_dict_lookup_str(i64 %t278, %ArchxStr { i64 28542638957264899, i64 0 })
  %t280 = icmp sge i64 %t279, 0
  br i1 %t280, label %dupd.ok.74, label %dupd.miss.75
dupd.miss.75:
  call void @archx_key_fail()
  unreachable
dupd.ok.74:
  %t281 = and i64 %t278, -4
  %t282 = inttoptr i64 %t281 to ptr
  %t283 = getelementptr inbounds %ArchxDictHdr, ptr %t282, i32 0, i32 6
  %t284 = load ptr, ptr %t283, align 8
  %t285 = getelementptr inbounds %ArchxAny, ptr %t284, i64 %t279
  %t286 = load %ArchxAny, ptr %t285, align 8
  %t287 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 2, 1
  %t289 = extractvalue %ArchxAny %t286, 0
  %t290 = extractvalue %ArchxAny %t287, 0
  %t291 = icmp eq i64 %t289, 2
  %t292 = icmp eq i64 %t290, 2
  %t293 = and i1 %t291, %t292
  br i1 %t293, label %any.spec.int.76, label %any.spec.fltchk.77
any.spec.fltchk.77:
  %t294 = icmp eq i64 %t289, 3
  %t295 = icmp eq i64 %t290, 3
  %t296 = and i1 %t294, %t295
  br i1 %t296, label %any.spec.flt.78, label %any.spec.slow.79
any.spec.int.76:
  %t297 = extractvalue %ArchxAny %t286, 1
  %t298 = extractvalue %ArchxAny %t287, 1
  %t299 = add i64 %t297, %t298
  %t300 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %t299, 1
  store %ArchxAny %t300, ptr %any.spec.288, align 8
  br label %any.spec.merge.80
any.spec.flt.78:
  %t301 = extractvalue %ArchxAny %t286, 1
  %t302 = bitcast i64 %t301 to double
  %t303 = extractvalue %ArchxAny %t287, 1
  %t304 = bitcast i64 %t303 to double
  %t305 = fadd double %t302, %t304
  %t306 = bitcast double %t305 to i64
  %t307 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %t306, 1
  store %ArchxAny %t307, ptr %any.spec.288, align 8
  br label %any.spec.merge.80
any.spec.slow.79:
  %t308 = call fastcc %ArchxAny @archx_any_binop(%ArchxAny %t286, %ArchxAny %t287, i64 0, ptr null)
  store %ArchxAny %t308, ptr %any.spec.288, align 8
  br label %any.spec.merge.80
any.spec.merge.80:
  %t309 = load %ArchxAny, ptr %any.spec.288, align 8
  %t310 = extractvalue %ArchxAny %t286, 0
  %t311 = icmp ugt i64 %t310, 3
  br i1 %t311, label %any.drop.heap.81, label %any.drop.done.82
any.drop.heap.81:
  call fastcc void @archx_any_drop(%ArchxAny %t286)
  br label %any.drop.done.82
any.drop.done.82:
  store %ArchxAny %t309, ptr %t285, align 8
  %t312 = extractvalue %ArchxAny %t287, 0
  %t313 = icmp ugt i64 %t312, 3
  br i1 %t313, label %any.drop.heap.83, label %any.drop.done.84
any.drop.heap.83:
  call fastcc void @archx_any_drop(%ArchxAny %t287)
  br label %any.drop.done.84
any.drop.done.84:
  %t314 = load i64, ptr %var.hello.233, align 8
  %t315 = call fastcc i64 @archx_dict_lookup_str(i64 %t314, %ArchxStr { i64 7022344801102069764, i64 0 })
  %t316 = icmp sge i64 %t315, 0
  br i1 %t316, label %dget.ok.85, label %dget.miss.86
dget.miss.86:
  call void @archx_key_fail()
  unreachable
dget.ok.85:
  %t317 = and i64 %t314, -4
  %t318 = inttoptr i64 %t317 to ptr
  %t319 = getelementptr inbounds %ArchxDictHdr, ptr %t318, i32 0, i32 6
  %t320 = load ptr, ptr %t319, align 8
  %t321 = getelementptr inbounds %ArchxAny, ptr %t320, i64 %t315
  %t322 = load %ArchxAny, ptr %t321, align 8
  br label %any.clone.guard.87
any.clone.guard.87:
  %t323 = extractvalue %ArchxAny %t322, 0
  %t324 = icmp ugt i64 %t323, 3
  br i1 %t324, label %any.clone.heap.88, label %any.clone.done.89
any.clone.heap.88:
  %t325 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %t322)
  br label %any.clone.done.89
any.clone.done.89:
  %t326 = phi %ArchxAny [ %t322, %any.clone.guard.87 ], [ %t325, %any.clone.heap.88 ]
  %t327 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 0, 1
  %t328 = call fastcc %ArchxAny @archx_any_get_idx(%ArchxAny %t326, %ArchxAny %t327)
  %t329 = load i64, ptr %var.hello.233, align 8
  %t330 = call fastcc i64 @archx_dict_lookup_str(i64 %t329, %ArchxStr { i64 7022344801102069764, i64 0 })
  %t331 = icmp sge i64 %t330, 0
  br i1 %t331, label %dget.ok.90, label %dget.miss.91
dget.miss.91:
  call void @archx_key_fail()
  unreachable
dget.ok.90:
  %t332 = and i64 %t329, -4
  %t333 = inttoptr i64 %t332 to ptr
  %t334 = getelementptr inbounds %ArchxDictHdr, ptr %t333, i32 0, i32 6
  %t335 = load ptr, ptr %t334, align 8
  %t336 = getelementptr inbounds %ArchxAny, ptr %t335, i64 %t330
  %t337 = load %ArchxAny, ptr %t336, align 8
  br label %any.clone.guard.92
any.clone.guard.92:
  %t338 = extractvalue %ArchxAny %t337, 0
  %t339 = icmp ugt i64 %t338, 3
  br i1 %t339, label %any.clone.heap.93, label %any.clone.done.94
any.clone.heap.93:
  %t340 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %t337)
  br label %any.clone.done.94
any.clone.done.94:
  %t341 = phi %ArchxAny [ %t337, %any.clone.guard.92 ], [ %t340, %any.clone.heap.93 ]
  %t342 = call fastcc i64 @archx_any_len(%ArchxAny %t341)
  %t343 = load i64, ptr %var.hello.233, align 8
  %t344 = call fastcc i64 @archx_dict_lookup_str(i64 %t343, %ArchxStr { i64 28542638957264899, i64 0 })
  %t345 = icmp sge i64 %t344, 0
  br i1 %t345, label %dget.ok.95, label %dget.miss.96
dget.miss.96:
  call void @archx_key_fail()
  unreachable
dget.ok.95:
  %t346 = and i64 %t343, -4
  %t347 = inttoptr i64 %t346 to ptr
  %t348 = getelementptr inbounds %ArchxDictHdr, ptr %t347, i32 0, i32 6
  %t349 = load ptr, ptr %t348, align 8
  %t350 = getelementptr inbounds %ArchxAny, ptr %t349, i64 %t344
  %t351 = load %ArchxAny, ptr %t350, align 8
  br label %any.clone.guard.97
any.clone.guard.97:
  %t352 = extractvalue %ArchxAny %t351, 0
  %t353 = icmp ugt i64 %t352, 3
  br i1 %t353, label %any.clone.heap.98, label %any.clone.done.99
any.clone.heap.98:
  %t354 = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %t351)
  br label %any.clone.done.99
any.clone.done.99:
  %t355 = phi %ArchxAny [ %t351, %any.clone.guard.97 ], [ %t354, %any.clone.heap.98 ]
  call fastcc void @archx_str_print(%ArchxStr { i64 7816385761942437896, i64 979657071 }, i1 false)
  %t356 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t328, i1 false)
  %t357 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 7882834717102309382, i64 14963 }, i1 false)
  %t358 = call i32 @putchar(i32 32)
  %t359 = call i32 (ptr, ...) @printf(ptr @.fmt.int.elem, i64 %t342)
  %t360 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 4207883093157085188, i64 0 }, i1 false)
  %t361 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t355, i1 false)
  %t362 = call i32 @putchar(i32 10)
  %t363 = extractvalue %ArchxAny %t355, 0
  %t364 = icmp ugt i64 %t363, 3
  br i1 %t364, label %any.drop.heap.100, label %any.drop.done.101
any.drop.heap.100:
  call fastcc void @archx_any_drop(%ArchxAny %t355)
  br label %any.drop.done.101
any.drop.done.101:
  %t365 = extractvalue %ArchxAny %t341, 0
  %t366 = icmp ugt i64 %t365, 3
  br i1 %t366, label %any.drop.heap.102, label %any.drop.done.103
any.drop.heap.102:
  call fastcc void @archx_any_drop(%ArchxAny %t341)
  br label %any.drop.done.103
any.drop.done.103:
  %t367 = extractvalue %ArchxAny %t328, 0
  %t368 = icmp ugt i64 %t367, 3
  br i1 %t368, label %any.drop.heap.104, label %any.drop.done.105
any.drop.heap.104:
  call fastcc void @archx_any_drop(%ArchxAny %t328)
  br label %any.drop.done.105
any.drop.done.105:
  %t369 = extractvalue %ArchxAny %t327, 0
  %t370 = icmp ugt i64 %t369, 3
  br i1 %t370, label %any.drop.heap.106, label %any.drop.done.107
any.drop.heap.106:
  call fastcc void @archx_any_drop(%ArchxAny %t327)
  br label %any.drop.done.107
any.drop.done.107:
  %t371 = extractvalue %ArchxAny %t326, 0
  %t372 = icmp ugt i64 %t371, 3
  br i1 %t372, label %any.drop.heap.108, label %any.drop.done.109
any.drop.heap.108:
  call fastcc void @archx_any_drop(%ArchxAny %t326)
  br label %any.drop.done.109
any.drop.done.109:
  %t373 = extractvalue %ArchxStr { i64 8458994031421030408, i64 1751215212 }, 0
  %t374 = extractvalue %ArchxStr { i64 8458994031421030408, i64 1751215212 }, 1
  %t375 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t373, 1
  %t376 = insertvalue %ArchxAny %t375, i64 %t374, 2
  store %ArchxAny %t376, ptr %var.name.377, align 8
  %t378 = ptrtoint ptr @.str.5 to i64
  %t379 = insertvalue %ArchxStr poison, i64 8027214857415688206, 0
  %t380 = insertvalue %ArchxStr %t379, i64 %t378, 1
  %t381 = load %ArchxAny, ptr %var.name.377, align 8
  %t382 = call fastcc %ArchxAny @archx_fn_19_collections_dynamic_13_summarize_tag(%ArchxAny %t381)
  call fastcc void @archx_str_print(%ArchxStr %t380, i1 false)
  %t383 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t382, i1 false)
  %t384 = call i32 @putchar(i32 10)
  %t385 = extractvalue %ArchxAny %t382, 0
  %t386 = icmp ugt i64 %t385, 3
  br i1 %t386, label %any.drop.heap.110, label %any.drop.done.111
any.drop.heap.110:
  call fastcc void @archx_any_drop(%ArchxAny %t382)
  br label %any.drop.done.111
any.drop.done.111:
  %t387 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 18, 1
  %t388 = load %ArchxAny, ptr %var.name.377, align 8
  %t389 = extractvalue %ArchxAny %t388, 0
  %t390 = icmp ugt i64 %t389, 3
  br i1 %t390, label %any.drop.heap.112, label %any.drop.done.113
any.drop.heap.112:
  call fastcc void @archx_any_drop(%ArchxAny %t388)
  br label %any.drop.done.113
any.drop.done.113:
  store %ArchxAny %t387, ptr %var.name.377, align 8
  %t391 = ptrtoint ptr @.str.6 to i64
  %t392 = insertvalue %ArchxStr poison, i64 7310580661927018509, 0
  %t393 = insertvalue %ArchxStr %t392, i64 %t391, 1
  %t394 = load %ArchxAny, ptr %var.name.377, align 8
  %t395 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 7, 1
  %t397 = extractvalue %ArchxAny %t394, 0
  %t398 = extractvalue %ArchxAny %t395, 0
  %t399 = icmp eq i64 %t397, 2
  %t400 = icmp eq i64 %t398, 2
  %t401 = and i1 %t399, %t400
  br i1 %t401, label %any.spec.int.114, label %any.spec.fltchk.115
any.spec.fltchk.115:
  %t402 = icmp eq i64 %t397, 3
  %t403 = icmp eq i64 %t398, 3
  %t404 = and i1 %t402, %t403
  br i1 %t404, label %any.spec.flt.116, label %any.spec.slow.117
any.spec.int.114:
  %t405 = extractvalue %ArchxAny %t394, 1
  %t406 = extractvalue %ArchxAny %t395, 1
  %t407 = add i64 %t405, %t406
  %t408 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %t407, 1
  store %ArchxAny %t408, ptr %any.spec.396, align 8
  br label %any.spec.merge.118
any.spec.flt.116:
  %t409 = extractvalue %ArchxAny %t394, 1
  %t410 = bitcast i64 %t409 to double
  %t411 = extractvalue %ArchxAny %t395, 1
  %t412 = bitcast i64 %t411 to double
  %t413 = fadd double %t410, %t412
  %t414 = bitcast double %t413 to i64
  %t415 = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %t414, 1
  store %ArchxAny %t415, ptr %any.spec.396, align 8
  br label %any.spec.merge.118
any.spec.slow.117:
  %t416 = call fastcc %ArchxAny @archx_any_binop(%ArchxAny %t394, %ArchxAny %t395, i64 0, ptr null)
  store %ArchxAny %t416, ptr %any.spec.396, align 8
  br label %any.spec.merge.118
any.spec.merge.118:
  %t417 = load %ArchxAny, ptr %any.spec.396, align 8
  %t418 = call fastcc %ArchxAny @archx_fn_19_collections_dynamic_13_summarize_tag(%ArchxAny %t417)
  call fastcc void @archx_str_print(%ArchxStr %t393, i1 false)
  %t419 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t418, i1 false)
  %t420 = call i32 @putchar(i32 10)
  %t421 = extractvalue %ArchxAny %t418, 0
  %t422 = icmp ugt i64 %t421, 3
  br i1 %t422, label %any.drop.heap.119, label %any.drop.done.120
any.drop.heap.119:
  call fastcc void @archx_any_drop(%ArchxAny %t418)
  br label %any.drop.done.120
any.drop.done.120:
  %t423 = extractvalue %ArchxAny %t417, 0
  %t424 = icmp ugt i64 %t423, 3
  br i1 %t424, label %any.drop.heap.121, label %any.drop.done.122
any.drop.heap.121:
  call fastcc void @archx_any_drop(%ArchxAny %t417)
  br label %any.drop.done.122
any.drop.done.122:
  %t425 = extractvalue %ArchxAny %t395, 0
  %t426 = icmp ugt i64 %t425, 3
  br i1 %t426, label %any.drop.heap.123, label %any.drop.done.124
any.drop.heap.123:
  call fastcc void @archx_any_drop(%ArchxAny %t395)
  br label %any.drop.done.124
any.drop.done.124:
  %t427 = extractvalue %ArchxStr { i64 8243110639908683781, i64 49 }, 0
  %t428 = extractvalue %ArchxStr { i64 8243110639908683781, i64 49 }, 1
  %t429 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t427, 1
  %t430 = insertvalue %ArchxAny %t429, i64 %t428, 2
  %t431 = extractvalue %ArchxStr { i64 8243110639908683781, i64 50 }, 0
  %t432 = extractvalue %ArchxStr { i64 8243110639908683781, i64 50 }, 1
  %t433 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %t431, 1
  %t434 = insertvalue %ArchxAny %t433, i64 %t432, 2
  %t435 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 7, 1
  %t436 = call noalias align 16 ptr @malloc(i64 72)
  %t437 = icmp eq ptr %t436, null
  br i1 %t437, label %alloc.oom.126, label %alloc.ok.125
alloc.oom.126:
  call void @archx_oom_fail()
  unreachable
alloc.ok.125:
  %t438 = getelementptr inbounds %ArchxAny, ptr %t436, i64 0
  store %ArchxAny %t430, ptr %t438, align 8
  %t439 = getelementptr inbounds %ArchxAny, ptr %t436, i64 1
  store %ArchxAny %t434, ptr %t439, align 8
  %t440 = getelementptr inbounds %ArchxAny, ptr %t436, i64 2
  store %ArchxAny %t435, ptr %t440, align 8
  %t441 = insertvalue %ArchxVec poison, i64 3, 0
  %t442 = insertvalue %ArchxVec %t441, i64 3, 1
  %t443 = insertvalue %ArchxVec %t442, ptr %t436, 2
  %t444 = call noalias align 16 ptr @malloc(i64 24)
  %t445 = icmp eq ptr %t444, null
  br i1 %t445, label %alloc.oom.128, label %alloc.ok.127
alloc.oom.128:
  call void @archx_oom_fail()
  unreachable
alloc.ok.127:
  store %ArchxVec %t443, ptr %t444, align 8
  %t446 = ptrtoint ptr %t444 to i64
  %t447 = or i64 %t446, 1
  %t448 = insertvalue %ArchxAny { i64 5, i64 0, i64 0 }, i64 %t447, 1
  %t449 = load %ArchxAny, ptr %var.name.377, align 8
  %t450 = extractvalue %ArchxAny %t449, 0
  %t451 = icmp ugt i64 %t450, 3
  br i1 %t451, label %any.drop.heap.129, label %any.drop.done.130
any.drop.heap.129:
  call fastcc void @archx_any_drop(%ArchxAny %t449)
  br label %any.drop.done.130
any.drop.done.130:
  store %ArchxAny %t448, ptr %var.name.377, align 8
  %t452 = ptrtoint ptr @.str.7 to i64
  %t453 = insertvalue %ArchxStr poison, i64 8026089026228322317, 0
  %t454 = insertvalue %ArchxStr %t453, i64 %t452, 1
  %t455 = load %ArchxAny, ptr %var.name.377, align 8
  %t456 = call fastcc %ArchxAny @archx_fn_19_collections_dynamic_13_summarize_tag(%ArchxAny %t455)
  %t457 = load %ArchxAny, ptr %var.name.377, align 8
  %t458 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t459 = extractvalue { i64, i1 } %t458, 0
  %t460 = extractvalue { i64, i1 } %t458, 1
  br i1 %t460, label %overflow.neg.131, label %overflow.ok.132
overflow.neg.131:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.132:
  %t461 = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %t459, 1
  %t462 = call fastcc %ArchxAny @archx_any_get_idx(%ArchxAny %t457, %ArchxAny %t461)
  call fastcc void @archx_str_print(%ArchxStr %t454, i1 false)
  %t463 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t456, i1 false)
  %t464 = call i32 @putchar(i32 32)
  call fastcc void @archx_str_print(%ArchxStr { i64 8391157647205728261, i64 58 }, i1 false)
  %t465 = call i32 @putchar(i32 32)
  call fastcc void @archx_any_print(%ArchxAny %t462, i1 false)
  %t466 = call i32 @putchar(i32 10)
  %t467 = extractvalue %ArchxAny %t462, 0
  %t468 = icmp ugt i64 %t467, 3
  br i1 %t468, label %any.drop.heap.133, label %any.drop.done.134
any.drop.heap.133:
  call fastcc void @archx_any_drop(%ArchxAny %t462)
  br label %any.drop.done.134
any.drop.done.134:
  %t469 = extractvalue %ArchxAny %t461, 0
  %t470 = icmp ugt i64 %t469, 3
  br i1 %t470, label %any.drop.heap.135, label %any.drop.done.136
any.drop.heap.135:
  call fastcc void @archx_any_drop(%ArchxAny %t461)
  br label %any.drop.done.136
any.drop.done.136:
  %t471 = extractvalue %ArchxAny %t456, 0
  %t472 = icmp ugt i64 %t471, 3
  br i1 %t472, label %any.drop.heap.137, label %any.drop.done.138
any.drop.heap.137:
  call fastcc void @archx_any_drop(%ArchxAny %t456)
  br label %any.drop.done.138
any.drop.done.138:
  %t473 = load %ArchxAny, ptr %var.name.377, align 8
  %t474 = extractvalue %ArchxAny %t473, 0
  %t475 = icmp ugt i64 %t474, 3
  br i1 %t475, label %any.drop.heap.139, label %any.drop.done.140
any.drop.heap.139:
  call fastcc void @archx_any_drop(%ArchxAny %t473)
  br label %any.drop.done.140
any.drop.done.140:
  %t476 = load i64, ptr %var.hello.233, align 8
  call fastcc void @archx_dict_drop_s_y(i64 %t476)
  call void @free(ptr %t85)
  %t477 = load i64, ptr %var.unique_ids.45, align 8
  call fastcc void @archx_set_drop_i(i64 %t477)
  %t478 = load %ArchxVec, ptr %var.words.12, align 8
  call fastcc void @archx_vec_drop_s(%ArchxVec %t478)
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
  %inext = add nuw nsw i64 %i, 1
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
  %inext = add nuw nsw i64 %i, 1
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
  %inext = add nuw nsw i64 %i, 1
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
  %inext = add nuw nsw i64 %i, 1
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
  %inext = add nuw nsw i64 %i, 1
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
  %inext = add nuw nsw i64 %i, 1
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
  %t5 = call noalias align 16 ptr @malloc(i64 %t4)
  %t6 = icmp eq ptr %t5, null
  br i1 %t6, label %alloc.oom.3, label %alloc.ok.2
alloc.oom.3:
  call void @archx_oom_fail()
  unreachable
alloc.ok.2:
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
  %inext = add nuw nsw i64 %i, 1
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
  %inext = add nuw nsw i64 %i, 1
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
  %inext = add nuw nsw i64 %i, 1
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

define private fastcc noalias nonnull align 16 ptr @archx_region_alloc_slow(ptr %reg, i64 %aligned) noinline {
entry:
  %min_body = icmp slt i64 %aligned, 65536
  %body_sz = select i1 %min_body, i64 65536, i64 %aligned
  %ovf_chk = icmp sgt i64 %body_sz, 9223372036854775791
  br i1 %ovf_chk, label %oom, label %do_malloc
do_malloc:
  %tot = add nuw nsw i64 %body_sz, 16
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

define private fastcc noalias nonnull align 16 ptr @archx_region_alloc_fallback(ptr %reg, i64 %aligned) noinline {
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

define private fastcc noalias nonnull align 16 ptr @archx_region_alloc(ptr %reg, i64 %size) alwaysinline {
entry:
  %z = icmp sle i64 %size, 0
  %sz = select i1 %z, i64 16, i64 %size
  %too_big = icmp sgt i64 %sz, 9223372036854775776
  br i1 %too_big, label %oom, label %align_ok
oom:
  call void @archx_oom_fail()
  unreachable
align_ok:
  %a1 = add nuw nsw i64 %sz, 15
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
  %rem = sub nuw nsw i64 %len, 4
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
  %bnext = add nuw nsw i64 %bi, 1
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
  %tot = add nuw nsw i64 %alen, %blen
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
  %pref_sh = shl nuw i64 %pref64, 32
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
  %pref_sh = shl nuw i64 %pref64, 32
  %w0_out = or i64 %len, %pref_sh
  %ls0 = insertvalue %ArchxStr poison, i64 %w0_out, 0
  %ls1 = insertvalue %ArchxStr %ls0, i64 %w1_out, 1
  ret %ArchxStr %ls1
}


define private fastcc i64 @archx_fmt_float_buf(double %x, ptr %buf) nounwind {
entry:
  ; Python prints the shortest decimal that round-trips back to the same double. Start at 15
  ; significant digits and widen to 16 then 17 until `strtod` agrees again.
  %n15 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.g15, double %x)
  %back15 = call double @strtod(ptr nonnull %buf, ptr null)
  %eq15 = fcmp oeq double %back15, %x
  br i1 %eq15, label %done, label %try16
try16:
  %n16 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.g16, double %x)
  %back16 = call double @strtod(ptr nonnull %buf, ptr null)
  %eq16 = fcmp oeq double %back16, %x
  br i1 %eq16, label %done, label %try17
try17:
  %n17 = call i32 (ptr, ptr, ...) @sprintf(ptr nonnull %buf, ptr @.fmt.g17, double %x)
  br label %done
done:
  %n32 = phi i32 [ %n15, %entry ], [ %n16, %try16 ], [ %n17, %try17 ]
  %n = sext i32 %n32 to i64
  %pos = icmp sgt i64 %n, 0
  br i1 %pos, label %scan, label %ret_orig
scan:
  %i = phi i64 [ 0, %done ], [ %inext, %scan_step ]
  %cp = getelementptr inbounds i8, ptr %buf, i64 %i
  %ch = load i8, ptr %cp, align 1
  %is_dot = icmp eq i8 %ch, 46
  %is_e = icmp eq i8 %ch, 101
  %is_E = icmp eq i8 %ch, 69
  %is_n = icmp eq i8 %ch, 110
  %is_N = icmp eq i8 %ch, 78
  %is_i = icmp eq i8 %ch, 105
  %is_I = icmp eq i8 %ch, 73
  %o1 = or i1 %is_dot, %is_e
  %o2 = or i1 %o1, %is_E
  %o3 = or i1 %o2, %is_n
  %o4 = or i1 %o3, %is_N
  %o5 = or i1 %o4, %is_i
  %special = or i1 %o5, %is_I
  br i1 %special, label %ret_orig, label %scan_step
scan_step:
  %inext = add nuw nsw i64 %i, 1
  %more = icmp slt i64 %inext, %n
  br i1 %more, label %scan, label %append_dot0
append_dot0:
  %p0 = getelementptr inbounds i8, ptr %buf, i64 %n
  store i8 46, ptr %p0, align 1
  %n1 = add nuw nsw i64 %n, 1
  %p1 = getelementptr inbounds i8, ptr %buf, i64 %n1
  store i8 48, ptr %p1, align 1
  %n2 = add nuw nsw i64 %n, 2
  %p2 = getelementptr inbounds i8, ptr %buf, i64 %n2
  store i8 0, ptr %p2, align 1
  ret i64 %n2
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
  %sh = shl nuw i64 %b64, 32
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
  %tot = mul nuw nsw i64 %slen, %n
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
  %off = mul nuw nsw i64 %k, %slen
  %dp = getelementptr inbounds i8, ptr %dst, i64 %off
  call void @llvm.memcpy.p0.p0.i64(ptr nonnull align 1 %dp, ptr nonnull align 1 %src, i64 %slen, i1 false)
  %knext = add nuw nsw i64 %k, 1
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

@.err.negexp = private unnamed_addr constant [83 x i8] c"archx runtime panic: negative exponent in integer `**` (convert to `float` first)\0A\00", align 1

define private void @archx_neg_exp_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.negexp)
  call void @exit(i32 101)
  unreachable
}

@.err.zstep = private unnamed_addr constant [63 x i8] c"archx runtime panic: `range()` step argument must not be zero\0A\00", align 1

define private void @archx_zero_step_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.zstep)
  call void @exit(i32 101)
  unreachable
}

declare i32 @sprintf(ptr nocapture writeonly, ptr nocapture readonly, ...) nounwind
declare double @strtod(ptr nocapture readonly, ptr nocapture writeonly) nounwind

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
  %inext = add nuw nsw i64 %i, 1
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
  %i_next = add nuw nsw i64 %i, 1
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
@.any.unhash = private unnamed_addr constant [36 x i8] c"mutable list/dict/set is unhashable\00", align 1
@.any.badop = private unnamed_addr constant [48 x i8] c"unsupported operand types for dynamic operation\00", align 1
@.any.badidx = private unnamed_addr constant [59 x i8] c"dynamic value is not subscriptable or index has wrong type\00", align 1
@.any.badlen = private unnamed_addr constant [41 x i8] c"object of this dynamic type has no len()\00", align 1
@.tn.none = private unnamed_addr constant [9 x i8] c"NoneType\00", align 1
@.tn.bool = private unnamed_addr constant [5 x i8] c"bool\00", align 1
@.tn.int = private unnamed_addr constant [4 x i8] c"int\00", align 1
@.tn.float = private unnamed_addr constant [6 x i8] c"float\00", align 1
@.tn.str = private unnamed_addr constant [4 x i8] c"str\00", align 1
@.tn.list = private unnamed_addr constant [5 x i8] c"list\00", align 1
@.tn.dict = private unnamed_addr constant [5 x i8] c"dict\00", align 1
@.tn.set = private unnamed_addr constant [4 x i8] c"set\00", align 1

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
  %is_list = icmp eq i64 %tag, 5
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
  br i1 %is_big, label %d_big, label %done
d_big:
  %bp = inttoptr i64 %w2 to ptr
  %bz = icmp eq ptr %bp, null
  br i1 %bz, label %done, label %d_big_do
d_big_do:
  call void @free(ptr %bp)
  ret void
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
  %is_list = icmp eq i64 %tag, 5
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
  %al0 = insertvalue %ArchxAny { i64 5, i64 0, i64 0 }, i64 %nct, 1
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
  br i1 %is_big, label %c_big, label %c_self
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
  br i1 %is_big, label %h_big, label %unhash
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
unhash:
  call void @archx_type_fail(ptr @.any.unhash)
  unreachable
}

define private fastcc i1 @archx_any_eq(%ArchxAny %a, %ArchxAny %b) {
entry:
  %ta = extractvalue %ArchxAny %a, 0
  %tb = extractvalue %ArchxAny %b, 0
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %na1 = icmp uge i64 %ta, 1
  %na2 = icmp ule i64 %ta, 3
  %na = and i1 %na1, %na2
  %nb1 = icmp uge i64 %tb, 1
  %nb2 = icmp ule i64 %tb, 3
  %nb = and i1 %nb1, %nb2
  %both_num = and i1 %na, %nb
  br i1 %both_num, label %num_eq, label %same_tag_chk
num_eq:
  %fa_is = icmp eq i64 %ta, 3
  %fb_is = icmp eq i64 %tb, 3
  %any_flt = or i1 %fa_is, %fb_is
  br i1 %any_flt, label %flt_eq, label %int_eq
int_eq:
  %ieq = icmp eq i64 %wa1, %wb1
  ret i1 %ieq
flt_eq:
  %da_b = bitcast i64 %wa1 to double
  %da_i = sitofp i64 %wa1 to double
  %da = select i1 %fa_is, double %da_b, double %da_i
  %db_b = bitcast i64 %wb1 to double
  %db_i = sitofp i64 %wb1 to double
  %db = select i1 %fb_is, double %db_b, double %db_i
  %feq = fcmp oeq double %da, %db
  ret i1 %feq
same_tag_chk:
  %teq = icmp eq i64 %ta, %tb
  br i1 %teq, label %by_tag, label %ret_f
ret_f:
  ret i1 false
by_tag:
  %is0 = icmp eq i64 %ta, 0
  br i1 %is0, label %ret_t, label %chk_str
ret_t:
  ret i1 true
chk_str:
  %is4 = icmp eq i64 %ta, 4
  br i1 %is4, label %eq_str, label %chk_list
eq_str:
  %wa2 = extractvalue %ArchxAny %a, 2
  %wb2 = extractvalue %ArchxAny %b, 2
  %sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0
  %sa = insertvalue %ArchxStr %sa0, i64 %wa2, 1
  %sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0
  %sb = insertvalue %ArchxStr %sb0, i64 %wb2, 1
  %seq = call fastcc i1 @archx_str_eq(%ArchxStr %sa, %ArchxStr %sb)
  ret i1 %seq
chk_list:
  %is5 = icmp eq i64 %ta, 5
  br i1 %is5, label %eq_list, label %chk_dict
eq_list:
  %ra = and i64 %wa1, -4
  %rb = and i64 %wb1, -4
  %lpa = inttoptr i64 %ra to ptr
  %lpb = inttoptr i64 %rb to ptr
  %va = load %ArchxVec, ptr %lpa, align 8
  %vb = load %ArchxVec, ptr %lpb, align 8
  %la = extractvalue %ArchxVec %va, 0
  %lb = extractvalue %ArchxVec %vb, 0
  %lleq = icmp eq i64 %la, %lb
  br i1 %lleq, label %lloop_init, label %ret_f
lloop_init:
  %da_p = extractvalue %ArchxVec %va, 2
  %db_p = extractvalue %ArchxVec %vb, 2
  br label %lloop_cond
lloop_cond:
  %li = phi i64 [ 0, %lloop_init ], [ %li_next, %lloop_next ]
  %lmore = icmp slt i64 %li, %la
  br i1 %lmore, label %lloop_body, label %ret_t
lloop_body:
  %ea_p = getelementptr inbounds %ArchxAny, ptr %da_p, i64 %li
  %eb_p = getelementptr inbounds %ArchxAny, ptr %db_p, i64 %li
  %ea = load %ArchxAny, ptr %ea_p, align 8
  %eb = load %ArchxAny, ptr %eb_p, align 8
  %eeq = call fastcc i1 @archx_any_eq(%ArchxAny %ea, %ArchxAny %eb)
  br i1 %eeq, label %lloop_next, label %ret_f
lloop_next:
  %li_next = add nuw nsw i64 %li, 1
  br label %lloop_cond
chk_dict:
  %dra = and i64 %wa1, -4
  %drb = and i64 %wb1, -4
  %dha = inttoptr i64 %dra to ptr
  %dhb = inttoptr i64 %drb to ptr
  %dla = load i64, ptr %dha, align 8
  %dlb = load i64, ptr %dhb, align 8
  %dleq = icmp eq i64 %dla, %dlb
  br i1 %dleq, label %dloop_init, label %ret_f
dloop_init:
  %akp_p = getelementptr inbounds %ArchxDictHdr, ptr %dha, i32 0, i32 5
  %avp_p = getelementptr inbounds %ArchxDictHdr, ptr %dha, i32 0, i32 6
  %bvp_p = getelementptr inbounds %ArchxDictHdr, ptr %dhb, i32 0, i32 6
  %akeys = load ptr, ptr %akp_p, align 8
  %avals = load ptr, ptr %avp_p, align 8
  %bvals = load ptr, ptr %bvp_p, align 8
  %is_dict_t = icmp eq i64 %ta, 6
  br label %dloop_cond
dloop_cond:
  %di = phi i64 [ 0, %dloop_init ], [ %di_next, %dloop_next ]
  %dmore = icmp slt i64 %di, %dla
  br i1 %dmore, label %dloop_body, label %ret_t
dloop_body:
  %ak_p = getelementptr inbounds %ArchxAny, ptr %akeys, i64 %di
  %ak = load %ArchxAny, ptr %ak_p, align 8
  %bidx = call fastcc i64 @archx_dict_lookup_any(i64 %wb1, %ArchxAny %ak)
  %bfound = icmp sge i64 %bidx, 0
  br i1 %bfound, label %dchk_val, label %ret_f
dchk_val:
  br i1 %is_dict_t, label %dchk_dv, label %dloop_next
dchk_dv:
  %av_p = getelementptr inbounds %ArchxAny, ptr %avals, i64 %di
  %bv_p = getelementptr inbounds %ArchxAny, ptr %bvals, i64 %bidx
  %av = load %ArchxAny, ptr %av_p, align 8
  %bv = load %ArchxAny, ptr %bv_p, align 8
  %veq = call fastcc i1 @archx_any_eq(%ArchxAny %av, %ArchxAny %bv)
  br i1 %veq, label %dloop_next, label %ret_f
dloop_next:
  %di_next = add nuw nsw i64 %di, 1
  br label %dloop_cond
}

define private fastcc %ArchxStr @archx_any_type_name(%ArchxAny %v) {
entry:
  %tag = extractvalue %ArchxAny %v, 0
  %is0 = icmp eq i64 %tag, 0
  br i1 %is0, label %t0, label %c1
t0:
  %s0 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.none, i64 8, ptr null)
  ret %ArchxStr %s0
c1:
  %is1 = icmp eq i64 %tag, 1
  br i1 %is1, label %t1, label %c2
t1:
  %s1 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.bool, i64 4, ptr null)
  ret %ArchxStr %s1
c2:
  %is2 = icmp eq i64 %tag, 2
  br i1 %is2, label %t2, label %c3
t2:
  %s2 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.int, i64 3, ptr null)
  ret %ArchxStr %s2
c3:
  %is3 = icmp eq i64 %tag, 3
  br i1 %is3, label %t3, label %c4
t3:
  %s3 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.float, i64 5, ptr null)
  ret %ArchxStr %s3
c4:
  %is4 = icmp eq i64 %tag, 4
  br i1 %is4, label %t4, label %c5
t4:
  %s4 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.str, i64 3, ptr null)
  ret %ArchxStr %s4
c5:
  %is5 = icmp eq i64 %tag, 5
  br i1 %is5, label %t5, label %c6
t5:
  %s5 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.list, i64 4, ptr null)
  ret %ArchxStr %s5
c6:
  %is6 = icmp eq i64 %tag, 6
  br i1 %is6, label %t6, label %c8
c8:
  ; AX-027: a boxed big int is still an `int`.
  %is8 = icmp eq i64 %tag, 8
  br i1 %is8, label %t2, label %t7
t6:
  %s6 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.dict, i64 4, ptr null)
  ret %ArchxStr %s6
t7:
  %s7 = call fastcc %ArchxStr @archx_str_from_slice(ptr @.tn.set, i64 3, ptr null)
  ret %ArchxStr %s7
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
  br i1 %is4, label %s_str, label %s_other
s_str:
  %ss0 = insertvalue %ArchxStr poison, i64 %w1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %w2, 1
  %rc = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %ss1)
  ret %ArchxStr %rc
s_other:
  %rt = call fastcc %ArchxStr @archx_any_type_name(%ArchxAny %v)
  ret %ArchxStr %rt
}

define private fastcc void @archx_any_print(%ArchxAny %v, i1 %newline) {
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
  br i1 %is5, label %p_list, label %p_dictset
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
  call fastcc void @archx_any_print(%ArchxAny %le, i1 false)
  %li_next = add nuw nsw i64 %li, 1
  br label %ll_cond
ll_done:
  %lc = call i32 (ptr, ...) @printf(ptr @.fmt.rbrack.inline)
  br label %finish_nl
p_dictset:
  %do = call i32 (ptr, ...) @printf(ptr @.fmt.lbrace)
  %draw = and i64 %w1, -4
  %dz = icmp eq i64 %draw, 0
  br i1 %dz, label %dd_done, label %dd_init
dd_init:
  %dh = inttoptr i64 %draw to ptr
  %dlen = load i64, ptr %dh, align 8
  %dkp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 5
  %dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6
  %dkeys = load ptr, ptr %dkp, align 8
  %dvals = load ptr, ptr %dvp, align 8
  %is_d = icmp eq i64 %tag, 6
  br label %dd_cond
dd_cond:
  %di = phi i64 [ 0, %dd_init ], [ %di_next, %dd_next ]
  %dmore = icmp slt i64 %di, %dlen
  br i1 %dmore, label %dd_body, label %dd_done
dd_body:
  %dgt0 = icmp sgt i64 %di, 0
  br i1 %dgt0, label %dd_sep, label %dd_key
dd_sep:
  %dsc = call i32 (ptr, ...) @printf(ptr @.fmt.sep)
  br label %dd_key
dd_key:
  %dk_e = getelementptr inbounds %ArchxAny, ptr %dkeys, i64 %di
  %dkv = load %ArchxAny, ptr %dk_e, align 8
  call fastcc void @archx_any_print(%ArchxAny %dkv, i1 false)
  br i1 %is_d, label %dd_val, label %dd_next
dd_val:
  %dcol = call i32 (ptr, ...) @printf(ptr @.fmt.colon)
  %dv_e = getelementptr inbounds %ArchxAny, ptr %dvals, i64 %di
  %dvv = load %ArchxAny, ptr %dv_e, align 8
  call fastcc void @archx_any_print(%ArchxAny %dvv, i1 false)
  br label %dd_next
dd_next:
  %di_next = add nuw nsw i64 %di, 1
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
  %ok = and i1 %ge5, %le7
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
  call void @archx_type_fail(ptr @.any.badlen)
  unreachable
}

define private fastcc %ArchxAny @archx_any_get_idx(%ArchxAny %target, %ArchxAny %idx) {
entry:
  %ttag = extractvalue %ArchxAny %target, 0
  %tw1 = extractvalue %ArchxAny %target, 1
  %tw2 = extractvalue %ArchxAny %target, 2
  %itag = extractvalue %ArchxAny %idx, 0
  %iw1 = extractvalue %ArchxAny %idx, 1
  %is_list = icmp eq i64 %ttag, 5
  br i1 %is_list, label %g_list, label %chk_dict
g_list:
  %i_ok = icmp eq i64 %itag, 2
  br i1 %i_ok, label %gl_idx, label %bad_idx
gl_idx:
  %lraw = and i64 %tw1, -4
  %lp = inttoptr i64 %lraw to ptr
  %lvec = load %ArchxVec, ptr %lp, align 8
  %llen = extractvalue %ArchxVec %lvec, 0
  %neg = icmp slt i64 %iw1, 0
  %adj = add i64 %iw1, %llen
  %eff = select i1 %neg, i64 %adj, i64 %iw1
  %oob = icmp uge i64 %eff, %llen
  br i1 %oob, label %gl_oob, label %gl_ok
gl_oob:
  call void @archx_bounds_fail(i64 %iw1, i64 %llen)
  unreachable
gl_ok:
  %ldat = extractvalue %ArchxVec %lvec, 2
  %ep = getelementptr inbounds %ArchxAny, ptr %ldat, i64 %eff
  %ev = load %ArchxAny, ptr %ep, align 8
  %ec = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %ev)
  ret %ArchxAny %ec
chk_dict:
  %is_dict = icmp eq i64 %ttag, 6
  br i1 %is_dict, label %g_dict, label %chk_str
g_dict:
  %didx = call fastcc i64 @archx_dict_lookup_any(i64 %tw1, %ArchxAny %idx)
  %dfound = icmp sge i64 %didx, 0
  br i1 %dfound, label %gd_ok, label %gd_miss
gd_miss:
  call void @archx_key_fail()
  unreachable
gd_ok:
  %draw = and i64 %tw1, -4
  %dh = inttoptr i64 %draw to ptr
  %dvp = getelementptr inbounds %ArchxDictHdr, ptr %dh, i32 0, i32 6
  %dvals = load ptr, ptr %dvp, align 8
  %vp = getelementptr inbounds %ArchxAny, ptr %dvals, i64 %didx
  %vv = load %ArchxAny, ptr %vp, align 8
  %vc = call fastcc %ArchxAny @archx_any_clone(%ArchxAny %vv)
  ret %ArchxAny %vc
chk_str:
  %is_str = icmp eq i64 %ttag, 4
  %si_ok = icmp eq i64 %itag, 2
  %sok = and i1 %is_str, %si_ok
  br i1 %sok, label %g_str, label %bad_idx
g_str:
  %slen = and i64 %tw1, 4294967295
  %sneg = icmp slt i64 %iw1, 0
  %sadj = add i64 %iw1, %slen
  %seff = select i1 %sneg, i64 %sadj, i64 %iw1
  %soob = icmp uge i64 %seff, %slen
  br i1 %soob, label %gs_oob, label %gs_ok
gs_oob:
  call void @archx_bounds_fail(i64 %iw1, i64 %slen)
  unreachable
gs_ok:
  %ss0 = insertvalue %ArchxStr poison, i64 %tw1, 0
  %ss1 = insertvalue %ArchxStr %ss0, i64 %tw2, 1
  %ch = call fastcc %ArchxStr @archx_str_byte_at(%ArchxStr %ss1, i64 %seff)
  %cw0 = extractvalue %ArchxStr %ch, 0
  %cw1 = extractvalue %ArchxStr %ch, 1
  %ar0 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %cw0, 1
  %ar1 = insertvalue %ArchxAny %ar0, i64 %cw1, 2
  ret %ArchxAny %ar1
bad_idx:
  call void @archx_type_fail(ptr @.any.badidx)
  unreachable
}

define private fastcc %ArchxAny @archx_any_binop(%ArchxAny %a, %ArchxAny %b, i64 %op, ptr %reg) {
entry:
  %ta = extractvalue %ArchxAny %a, 0
  %tb = extractvalue %ArchxAny %b, 0
  %wa1 = extractvalue %ArchxAny %a, 1
  %wb1 = extractvalue %ArchxAny %b, 1
  %na1 = icmp uge i64 %ta, 1
  %na2 = icmp ule i64 %ta, 3
  %na = and i1 %na1, %na2
  %nb1 = icmp uge i64 %tb, 1
  %nb2 = icmp ule i64 %tb, 3
  %nb = and i1 %nb1, %nb2
  %both_num = and i1 %na, %nb
  br i1 %both_num, label %num_op, label %chk_str_op
num_op:
  %fa_is = icmp eq i64 %ta, 3
  %fb_is = icmp eq i64 %tb, 3
  %any_f = or i1 %fa_is, %fb_is
  br i1 %any_f, label %flt_op, label %int_op
int_op:
  %op_add = icmp eq i64 %op, 0
  br i1 %op_add, label %i_add, label %ic_sub
i_add:
  %va = add i64 %wa1, %wb1
  br label %ret_int
ic_sub:
  %op_sub = icmp eq i64 %op, 1
  br i1 %op_sub, label %i_sub, label %ic_mul
i_sub:
  %vs = sub i64 %wa1, %wb1
  br label %ret_int
ic_mul:
  %op_mul = icmp eq i64 %op, 2
  br i1 %op_mul, label %i_mul, label %ic_div
i_mul:
  %vm = mul i64 %wa1, %wb1
  br label %ret_int
ic_div:
  %op_pow = icmp eq i64 %op, 6
  br i1 %op_pow, label %i_pow, label %ic_divrem
i_pow:
  %neg_e = icmp slt i64 %wb1, 0
  br i1 %neg_e, label %pow_err, label %pow_loop_init
pow_err:
  call void @archx_neg_exp_fail()
  unreachable
pow_loop_init:
  br label %pow_cond
pow_cond:
  %pe = phi i64 [ %wb1, %pow_loop_init ], [ %pe_next, %pow_step ]
  %pacc = phi i64 [ 1, %pow_loop_init ], [ %pacc_next, %pow_step ]
  %pbase = phi i64 [ %wa1, %pow_loop_init ], [ %pbase_next, %pow_step ]
  %pgz = icmp sgt i64 %pe, 0
  br i1 %pgz, label %pow_step, label %ret_int_pow
pow_step:
  %odd = and i64 %pe, 1
  %is_odd = icmp ne i64 %odd, 0
  %pmul = mul i64 %pacc, %pbase
  %pacc_next = select i1 %is_odd, i64 %pmul, i64 %pacc
  %pbase_next = mul i64 %pbase, %pbase
  %pe_next = lshr i64 %pe, 1
  br label %pow_cond
ret_int_pow:
  br label %ret_int
ic_divrem:
  %is_bitwise = icmp uge i64 %op, 7
  br i1 %is_bitwise, label %ret_int_bw, label %div_chk
div_chk:
  %bz = icmp eq i64 %wb1, 0
  br i1 %bz, label %div_z, label %div_ok
div_z:
  call void @archx_div_zero_fail()
  unreachable
div_ok:
  %is_min = icmp eq i64 %wa1, -9223372036854775808
  %is_m1 = icmp eq i64 %wb1, -1
  %ovf_d = and i1 %is_min, %is_m1
  %safe_b = select i1 %ovf_d, i64 1, i64 %wb1
  %q = sdiv i64 %wa1, %safe_b
  %r = srem i64 %wa1, %safe_b
  %op_div = icmp eq i64 %op, 3
  br i1 %op_div, label %i_div, label %ic_fdiv
i_div:
  %vd = select i1 %ovf_d, i64 -9223372036854775808, i64 %q
  br label %ret_int
ic_fdiv:
  %op_fdiv = icmp eq i64 %op, 4
  %r_nz = icmp ne i64 %r, 0
  %xr = xor i64 %wa1, %safe_b
  %diff_s = icmp slt i64 %xr, 0
  %need_adj = and i1 %r_nz, %diff_s
  br i1 %op_fdiv, label %i_fdiv, label %i_mod
i_fdiv:
  %qm1 = sub i64 %q, 1
  %vfd = select i1 %need_adj, i64 %qm1, i64 %q
  br label %ret_int
i_mod:
  %radj = add i64 %r, %safe_b
  %vmd = select i1 %need_adj, i64 %radj, i64 %r
  br label %ret_int
ret_int_bw:
  %op_and = icmp eq i64 %op, 7
  br i1 %op_and, label %i_and, label %ic_or
i_and:
  %vand = and i64 %wa1, %wb1
  br label %ret_int
ic_or:
  %op_or = icmp eq i64 %op, 8
  br i1 %op_or, label %i_or, label %ic_xor
i_or:
  %vor = or i64 %wa1, %wb1
  br label %ret_int
ic_xor:
  %op_xor = icmp eq i64 %op, 9
  br i1 %op_xor, label %i_xor, label %ic_shl
i_xor:
  %vxor = xor i64 %wa1, %wb1
  br label %ret_int
ic_shl:
  %op_shl = icmp eq i64 %op, 10
  br i1 %op_shl, label %i_shl, label %i_shr
i_shl:
  ; shift counts are taken modulo 64, like LLVM's masked shift
  %shl_clamped = and i64 %wb1, 63
  %vshl = shl i64 %wa1, %shl_clamped
  br label %ret_int
i_shr:
  %shr_clamped = and i64 %wb1, 63
  %vshr = ashr i64 %wa1, %shr_clamped
  br label %ret_int
ret_int:
  %ival = phi i64 [ %va, %i_add ], [ %vs, %i_sub ], [ %vm, %i_mul ], [ %pacc, %ret_int_pow ], [ %vd, %i_div ], [ %vfd, %i_fdiv ], [ %vmd, %i_mod ], [ %vand, %i_and ], [ %vor, %i_or ], [ %vxor, %i_xor ], [ %vshl, %i_shl ], [ %vshr, %i_shr ]
  %ri = insertvalue %ArchxAny { i64 2, i64 0, i64 0 }, i64 %ival, 1
  ret %ArchxAny %ri

flt_op:
  %da_b = bitcast i64 %wa1 to double
  %da_i = sitofp i64 %wa1 to double
  %da = select i1 %fa_is, double %da_b, double %da_i
  %db_b = bitcast i64 %wb1 to double
  %db_i = sitofp i64 %wb1 to double
  %db = select i1 %fb_is, double %db_b, double %db_i
  %f_add = icmp eq i64 %op, 0
  br i1 %f_add, label %fl_add, label %fc_sub
fl_add:
  %fva = fadd double %da, %db
  br label %ret_flt
fc_sub:
  %f_sub = icmp eq i64 %op, 1
  br i1 %f_sub, label %fl_sub, label %fc_mul
fl_sub:
  %fvs = fsub double %da, %db
  br label %ret_flt
fc_mul:
  %f_mul = icmp eq i64 %op, 2
  br i1 %f_mul, label %fl_mul, label %fc_pow
fl_mul:
  %fvm = fmul double %da, %db
  br label %ret_flt
fc_pow:
  %f_pow = icmp eq i64 %op, 6
  br i1 %f_pow, label %fl_pow, label %fc_div
fl_pow:
  %fvp = call double @llvm.pow.f64(double %da, double %db)
  br label %ret_flt
fc_div:
  %fbz = fcmp oeq double %db, 0.0
  br i1 %fbz, label %fdiv_z, label %fc_div_ok
fdiv_z:
  call void @archx_div_zero_fail()
  unreachable
fc_div_ok:
  %fq = fdiv double %da, %db
  %f_div = icmp eq i64 %op, 3
  br i1 %f_div, label %fl_div, label %fc_fdiv
fl_div:
  br label %ret_flt
fc_fdiv:
  %fflr = call double @llvm.floor.f64(double %fq)
  %f_fdiv = icmp eq i64 %op, 4
  br i1 %f_fdiv, label %fl_fdiv, label %fl_mod
fl_fdiv:
  br label %ret_flt
fl_mod:
  %fmulq = fmul double %fflr, %db
  %fmod = fsub double %da, %fmulq
  br label %ret_flt
ret_flt:
  %fval = phi double [ %fva, %fl_add ], [ %fvs, %fl_sub ], [ %fvm, %fl_mul ], [ %fvp, %fl_pow ], [ %fq, %fl_div ], [ %fflr, %fl_fdiv ], [ %fmod, %fl_mod ]
  %fbits = bitcast double %fval to i64
  %rf = insertvalue %ArchxAny { i64 3, i64 0, i64 0 }, i64 %fbits, 1
  ret %ArchxAny %rf

chk_str_op:
  %wa2 = extractvalue %ArchxAny %a, 2
  %wb2 = extractvalue %ArchxAny %b, 2
  %sa_is = icmp eq i64 %ta, 4
  %sb_is = icmp eq i64 %tb, 4
  %op0 = icmp eq i64 %op, 0
  %both_s = and i1 %sa_is, %sb_is
  %s_cat = and i1 %op0, %both_s
  br i1 %s_cat, label %do_scat, label %chk_srep
do_scat:
  %sa0 = insertvalue %ArchxStr poison, i64 %wa1, 0
  %sa = insertvalue %ArchxStr %sa0, i64 %wa2, 1
  %sb0 = insertvalue %ArchxStr poison, i64 %wb1, 0
  %sb = insertvalue %ArchxStr %sb0, i64 %wb2, 1
  %sc = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %sa, %ArchxStr %sb, ptr %reg)
  %sc0 = extractvalue %ArchxStr %sc, 0
  %sc1 = extractvalue %ArchxStr %sc, 1
  %rsc0 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %sc0, 1
  %rsc = insertvalue %ArchxAny %rsc0, i64 %sc1, 2
  ret %ArchxAny %rsc
chk_srep:
  %op2 = icmp eq i64 %op, 2
  %bi_is = icmp eq i64 %tb, 2
  %ai_is = icmp eq i64 %ta, 2
  %sr1 = and i1 %sa_is, %bi_is
  %sr2 = and i1 %ai_is, %sb_is
  %sr_any = or i1 %sr1, %sr2
  %do_sr = and i1 %op2, %sr_any
  br i1 %do_sr, label %srep_do, label %bad_op
srep_do:
  %r_sw0 = select i1 %sa_is, i64 %wa1, i64 %wb1
  %r_sw1 = select i1 %sa_is, i64 %wa2, i64 %wb2
  %r_cnt = select i1 %sa_is, i64 %wb1, i64 %wa1
  %rs0 = insertvalue %ArchxStr poison, i64 %r_sw0, 0
  %rs = insertvalue %ArchxStr %rs0, i64 %r_sw1, 1
  %rr = call fastcc %ArchxStr @archx_str_repeat(%ArchxStr %rs, i64 %r_cnt, ptr %reg)
  %rr0 = extractvalue %ArchxStr %rr, 0
  %rr1 = extractvalue %ArchxStr %rr, 1
  %rrr0 = insertvalue %ArchxAny { i64 4, i64 0, i64 0 }, i64 %rr0, 1
  %rrr = insertvalue %ArchxAny %rrr0, i64 %rr1, 2
  ret %ArchxAny %rrr
bad_op:
  call void @archx_type_fail(ptr @.any.badop)
  unreachable
}
@.err.key = private unnamed_addr constant [58 x i8] c"archx runtime panic: KeyError: key not found in dict/set\0A\00", align 1

define private void @archx_key_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.key)
  call void @exit(i32 101)
  unreachable
}
@.err.type = private unnamed_addr constant [36 x i8] c"archx runtime panic: TypeError: %s\0A\00", align 1

define private void @archx_type_fail(ptr %msg) cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.type, ptr %msg)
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
