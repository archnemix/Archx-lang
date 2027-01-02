; ModuleID = 'ci/out/if.ll'
source_filename = "if.archx.lang"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

@.fmt.int = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.true = private unnamed_addr constant [5 x i8] c"true\00", align 1
@.str.0 = private unnamed_addr constant [4 x i8] c"big\00", align 4
@__archx_any_loc = thread_local local_unnamed_addr global i64 0, align 8

; Function Attrs: nofree nounwind
define noundef i32 @main(i32 %argc, ptr nocapture readnone %argv) local_unnamed_addr #0 {
entry:
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @.str.0)
  %t4 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 1)
  %t9 = tail call i32 (ptr, ...) @printf(ptr nonnull dereferenceable(1) @.fmt.int, i64 -1)
  %puts1 = tail call i32 @puts(ptr nonnull dereferenceable(1) @.str.true)
  %puts2 = tail call i32 @puts(ptr nonnull dereferenceable(1) @.str.true)
  %puts3 = tail call i32 @puts(ptr nonnull dereferenceable(1) @.str.true)
  ret i32 0
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #0

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #0

attributes #0 = { nofree nounwind }

!llvm.module.flags = !{!0, !1, !2, !3}

!0 = !{i32 1, !"archx.dialect", !"native"}
!1 = !{i32 1, !"archx.directive_version", !"1"}
!2 = !{i32 1, !"archx.wrapping", !"false"}
!3 = !{i32 1, !"archx.safety_optouts", !"none"}
