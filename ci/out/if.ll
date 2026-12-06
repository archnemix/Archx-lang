; Archx LLVM IR module
source_filename = "if.archx.lang"
; archx.dialect=native version=1 source=directive

@.fmt.str = private unnamed_addr constant [4 x i8] c"%s\0A\00", align 1
@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.true = private unnamed_addr constant [5 x i8] c"true\00", align 1
@.str.false = private unnamed_addr constant [6 x i8] c"false\00", align 1
@.fmt.str.repr = private unnamed_addr constant [3 x i8] c"%s\00", align 1
@.str.0 = private unnamed_addr constant [4 x i8] c"big\00", align 4
@.str.1 = private unnamed_addr constant [6 x i8] c"small\00", align 4

define internal fastcc i64 @archx_fn_2_if_4_sign(i64 %arg.n) {
entry:
  %t0 = icmp sgt i64 %arg.n, 0
  br i1 %t0, label %if.then.0, label %if.else.1
if.then.0:
  ret i64 1
if.else.1:
  %t1 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 1)
  %t2 = extractvalue { i64, i1 } %t1, 0
  %t3 = extractvalue { i64, i1 } %t1, 1
  br i1 %t3, label %overflow.neg.3, label %overflow.ok.4
overflow.neg.3:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.4:
  ret i64 %t2
if.merge.2:
  unreachable
}

define i32 @main(i32 %argc, ptr %argv) {
entry:
  %bool.result.16 = alloca i1, align 1
  %t0 = icmp sgt i64 7, 5
  br i1 %t0, label %if.then.0, label %if.else.1
if.then.0:
  %t1 = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr @.str.0)
  br label %if.merge.2
if.else.1:
  %t2 = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr @.str.1)
  br label %if.merge.2
if.merge.2:
  %t3 = call fastcc i64 @archx_fn_2_if_4_sign(i64 5)
  %t4 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 %t3)
  %t5 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 5)
  %t6 = extractvalue { i64, i1 } %t5, 0
  %t7 = extractvalue { i64, i1 } %t5, 1
  br i1 %t7, label %overflow.neg.3, label %overflow.ok.4
overflow.neg.3:
  call void @archx_int_overflow_fail()
  unreachable
overflow.ok.4:
  %t8 = call fastcc i64 @archx_fn_2_if_4_sign(i64 %t6)
  %t9 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 %t8)
  %t10 = select i1 true, ptr @.str.true, ptr @.str.false
  %t11 = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr %t10)
  %t12 = xor i1 false, true
  %t13 = select i1 %t12, ptr @.str.true, ptr @.str.false
  %t14 = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr %t13)
  %t15 = icmp slt i64 1, 2
  store i1 false, ptr %bool.result.16, align 1
  br i1 %t15, label %bool.rhs.5, label %bool.merge.6
bool.rhs.5:
  %t17 = icmp slt i64 2, 3
  store i1 %t17, ptr %bool.result.16, align 1
  br label %bool.merge.6
bool.merge.6:
  %t18 = load i1, ptr %bool.result.16, align 1
  %t19 = select i1 %t18, ptr @.str.true, ptr @.str.false
  %t20 = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr %t19)
  ret i32 0
}

@.err.overflow = private unnamed_addr constant [39 x i8] c"archx runtime panic: integer overflow\0A\00", align 1

define private void @archx_int_overflow_fail() cold noreturn nounwind {
entry:
  %c = call i32 (ptr, ...) @printf(ptr @.err.overflow)
  call void @exit(i32 101)
  unreachable
}

declare i32 @printf(ptr nocapture readonly, ...)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64) nounwind readnone speculatable
declare void @exit(i32) cold noreturn nounwind

!llvm.module.flags = !{!0, !1, !2, !3}
!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
