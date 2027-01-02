; Archx LLVM IR module
source_filename = "hello.archx.lang"
; archx.dialect=native version=1 source=directive

@.fmt.str = private unnamed_addr constant [4 x i8] c"%s\0A\00", align 1
@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.0 = private unnamed_addr constant [14 x i8] c"Hello, Archx!\00", align 4
@.str.1 = private unnamed_addr constant [23 x i8] c"single quotes work too\00", align 4

define i32 @main(i32 %argc, ptr %argv) {
entry:
  %t0 = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr @.str.0)
  %t1 = call i32 (ptr, ...) @printf(ptr @.fmt.str, ptr @.str.1)
  %t2 = mul nsw i64 6, 7 ; archx.proof kind=no-overflow value=%t2 site=arithmetic line=6 detail=*: [6, 6] * [7, 7] => [42, 42] fits i64
  %t3 = call i32 (ptr, ...) @printf(ptr @.fmt.int, i64 %t2)
  ret i32 0
}

declare i32 @printf(ptr nocapture readonly, ...)
@__archx_any_loc = thread_local global i64 0, align 8


!llvm.module.flags = !{!0, !1, !2, !3}
!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}

!archx.proofs = !{!4}
!4 = !{!"function", !"main", !"value", !"%t2", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"6", !"detail", !"*: [6, 6] * [7, 7] => [42, 42] fits i64"}
