; ModuleID = 'ci/out/hello.ll'
source_filename = "hello.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.0 = private unnamed_addr constant [14 x i8] c"Hello, Archx!\00", align 4
@.str.1 = private unnamed_addr constant [23 x i8] c"single quotes work too\00", align 4
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8

; Function Attrs: nofree nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @.str.0)
  %puts1 = tail call i32 @puts(ptr nonnull dereferenceable(1) @.str.1)
  %t3 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 42)
  ret i32 0
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #0

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #0

attributes #0 = { nofree nounwind }

!llvm.module.flags = !{!0, !1, !2, !3}
!archx.proofs = !{!4}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
!4 = !{!"function", !"main", !"value", !"%t2", !"kind", !"no-overflow", !"site", !"arithmetic", !"line", !"6", !"detail", !"*: [6, 6] * [7, 7] => [42, 42] fits i64"}
