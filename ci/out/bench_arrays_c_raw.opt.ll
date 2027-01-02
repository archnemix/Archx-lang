; ModuleID = 'benchmarks/arrays_raw.c'
source_filename = "benchmarks/arrays_raw.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

@.str = private unnamed_addr constant [5 x i8] c"%ld\0A\00", align 1

; Function Attrs: nounwind uwtable
define dso_local noundef i32 @main() local_unnamed_addr #0 {
  %1 = tail call noalias dereferenceable_or_null(8000000) ptr @calloc(i64 noundef 1000000, i64 noundef 8) #6
  %2 = tail call noalias dereferenceable_or_null(8000000) ptr @calloc(i64 noundef 1000000, i64 noundef 8) #6
  %3 = tail call noalias dereferenceable_or_null(8000000) ptr @calloc(i64 noundef 1000000, i64 noundef 8) #6
  br label %4

4:                                                ; preds = %4, %0
  %5 = phi i64 [ 0, %0 ], [ %17, %4 ]
  %6 = trunc i64 %5 to i32
  %7 = mul nuw nsw i32 %6, 7
  %8 = add nuw nsw i32 %7, 3
  %9 = urem i32 %8, 1000
  %10 = zext nneg i32 %9 to i64
  %11 = getelementptr inbounds i64, ptr %1, i64 %5
  store i64 %10, ptr %11, align 8, !tbaa !5
  %12 = mul nuw nsw i32 %6, 13
  %13 = add nuw nsw i32 %12, 5
  %14 = urem i32 %13, 1000
  %15 = zext nneg i32 %14 to i64
  %16 = getelementptr inbounds i64, ptr %2, i64 %5
  store i64 %15, ptr %16, align 8, !tbaa !5
  %17 = add nuw nsw i64 %5, 1
  %18 = icmp eq i64 %17, 1000000
  br i1 %18, label %19, label %4, !llvm.loop !9

19:                                               ; preds = %4, %44
  %20 = phi i64 [ %53, %44 ], [ 0, %4 ]
  %21 = phi i64 [ %52, %44 ], [ 0, %4 ]
  %22 = insertelement <2 x i64> poison, i64 %20, i64 0
  %23 = shufflevector <2 x i64> %22, <2 x i64> poison, <2 x i32> zeroinitializer
  br label %24

24:                                               ; preds = %24, %19
  %25 = phi i64 [ 0, %19 ], [ %42, %24 ]
  %26 = getelementptr inbounds i64, ptr %1, i64 %25
  %27 = getelementptr inbounds i64, ptr %26, i64 2
  %28 = load <2 x i64>, ptr %26, align 8, !tbaa !5
  %29 = load <2 x i64>, ptr %27, align 8, !tbaa !5
  %30 = mul nsw <2 x i64> %28, <i64 3, i64 3>
  %31 = mul nsw <2 x i64> %29, <i64 3, i64 3>
  %32 = getelementptr inbounds i64, ptr %2, i64 %25
  %33 = getelementptr inbounds i64, ptr %32, i64 2
  %34 = load <2 x i64>, ptr %32, align 8, !tbaa !5
  %35 = load <2 x i64>, ptr %33, align 8, !tbaa !5
  %36 = add <2 x i64> %34, %23
  %37 = add <2 x i64> %35, %23
  %38 = add <2 x i64> %36, %30
  %39 = add <2 x i64> %37, %31
  %40 = getelementptr inbounds i64, ptr %3, i64 %25
  %41 = getelementptr inbounds i64, ptr %40, i64 2
  store <2 x i64> %38, ptr %40, align 8, !tbaa !5
  store <2 x i64> %39, ptr %41, align 8, !tbaa !5
  %42 = add nuw i64 %25, 4
  %43 = icmp eq i64 %42, 1000000
  br i1 %43, label %44, label %24, !llvm.loop !11

44:                                               ; preds = %24
  %45 = getelementptr inbounds i64, ptr %3, i64 %20
  %46 = load i64, ptr %45, align 8, !tbaa !5
  %47 = add nsw i64 %46, %21
  %48 = sub nuw nsw i64 999999, %20
  %49 = getelementptr inbounds i64, ptr %3, i64 %48
  %50 = load i64, ptr %49, align 8, !tbaa !5
  %51 = add nsw i64 %47, %50
  %52 = srem i64 %51, 1000000007
  %53 = add nuw nsw i64 %20, 1
  %54 = icmp eq i64 %53, 60
  br i1 %54, label %55, label %19, !llvm.loop !14

55:                                               ; preds = %44, %55
  %56 = phi i64 [ %67, %55 ], [ 0, %44 ]
  %57 = phi i64 [ %66, %55 ], [ %52, %44 ]
  %58 = getelementptr inbounds i64, ptr %3, i64 %56
  %59 = load i64, ptr %58, align 8, !tbaa !5
  %60 = add nsw i64 %59, %57
  %61 = srem i64 %60, 1000000007
  %62 = or disjoint i64 %56, 1
  %63 = getelementptr inbounds i64, ptr %3, i64 %62
  %64 = load i64, ptr %63, align 8, !tbaa !5
  %65 = add nsw i64 %64, %61
  %66 = srem i64 %65, 1000000007
  %67 = add nuw nsw i64 %56, 2
  %68 = icmp eq i64 %67, 1000000
  br i1 %68, label %69, label %55, !llvm.loop !15

69:                                               ; preds = %55
  tail call void @free(ptr noundef %1) #7
  tail call void @free(ptr noundef %2) #7
  tail call void @free(ptr noundef nonnull %3) #7
  %70 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i64 noundef %66)
  %71 = tail call noalias dereferenceable_or_null(5000000) ptr @malloc(i64 noundef 5000000) #8
  %72 = getelementptr inbounds i8, ptr %71, i64 2
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 1 dereferenceable(5000000) %72, i8 1, i64 4999998, i1 false), !tbaa !16
  store i8 0, ptr %71, align 1, !tbaa !16
  %73 = getelementptr inbounds i8, ptr %71, i64 1
  store i8 0, ptr %73, align 1, !tbaa !16
  br label %74

74:                                               ; preds = %87, %69
  %75 = phi i64 [ 4, %69 ], [ %89, %87 ]
  %76 = phi i64 [ 2, %69 ], [ %88, %87 ]
  %77 = getelementptr inbounds i8, ptr %71, i64 %76
  %78 = load i8, ptr %77, align 1, !tbaa !16, !range !18, !noundef !19
  %79 = icmp ne i8 %78, 0
  %80 = icmp ult i64 %75, 5000000
  %81 = and i1 %80, %79
  br i1 %81, label %82, label %87

82:                                               ; preds = %74, %82
  %83 = phi i64 [ %85, %82 ], [ %75, %74 ]
  %84 = getelementptr inbounds i8, ptr %71, i64 %83
  store i8 0, ptr %84, align 1, !tbaa !16
  %85 = add nuw nsw i64 %83, %76
  %86 = icmp ult i64 %85, 5000000
  br i1 %86, label %82, label %87, !llvm.loop !20

87:                                               ; preds = %82, %74
  %88 = add nuw nsw i64 %76, 1
  %89 = mul nsw i64 %88, %88
  %90 = icmp eq i64 %88, 2237
  br i1 %90, label %91, label %74, !llvm.loop !21

91:                                               ; preds = %87
  %92 = getelementptr i8, ptr %71, i64 2
  %93 = getelementptr i8, ptr %71, i64 3
  %94 = getelementptr i8, ptr %71, i64 4
  %95 = getelementptr i8, ptr %71, i64 5
  br label %96

96:                                               ; preds = %96, %91
  %97 = phi i64 [ 2, %91 ], [ %124, %96 ]
  %98 = phi i64 [ 0, %91 ], [ %123, %96 ]
  %99 = getelementptr inbounds i8, ptr %71, i64 %97
  %100 = load i8, ptr %99, align 1, !tbaa !16, !range !18, !noundef !19
  %101 = zext nneg i8 %100 to i64
  %102 = add nuw nsw i64 %98, %101
  %103 = or disjoint i64 %97, 1
  %104 = getelementptr inbounds i8, ptr %71, i64 %103
  %105 = load i8, ptr %104, align 1, !tbaa !16, !range !18, !noundef !19
  %106 = zext nneg i8 %105 to i64
  %107 = add nuw nsw i64 %102, %106
  %108 = getelementptr i8, ptr %92, i64 %97
  %109 = load i8, ptr %108, align 1, !tbaa !16, !range !18, !noundef !19
  %110 = zext nneg i8 %109 to i64
  %111 = add nuw nsw i64 %107, %110
  %112 = getelementptr i8, ptr %93, i64 %97
  %113 = load i8, ptr %112, align 1, !tbaa !16, !range !18, !noundef !19
  %114 = zext nneg i8 %113 to i64
  %115 = add nuw nsw i64 %111, %114
  %116 = getelementptr i8, ptr %94, i64 %97
  %117 = load i8, ptr %116, align 1, !tbaa !16, !range !18, !noundef !19
  %118 = zext nneg i8 %117 to i64
  %119 = add nuw nsw i64 %115, %118
  %120 = getelementptr i8, ptr %95, i64 %97
  %121 = load i8, ptr %120, align 1, !tbaa !16, !range !18, !noundef !19
  %122 = zext nneg i8 %121 to i64
  %123 = add nuw nsw i64 %119, %122
  %124 = add nuw nsw i64 %97, 6
  %125 = icmp eq i64 %124, 5000000
  br i1 %125, label %126, label %96, !llvm.loop !22

126:                                              ; preds = %96
  tail call void @free(ptr noundef nonnull %71) #7
  %127 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i64 noundef %123)
  ret i32 0
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #1

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @calloc(i64 noundef, i64 noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #3

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #4

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #5

attributes #0 = { nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #2 = { mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #3 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #4 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #5 = { nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #6 = { nounwind allocsize(0,1) }
attributes #7 = { nounwind }
attributes #8 = { nounwind allocsize(0) }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"Ubuntu clang version 18.1.3 (1ubuntu1)"}
!5 = !{!6, !6, i64 0}
!6 = !{!"long", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = distinct !{!9, !10}
!10 = !{!"llvm.loop.mustprogress"}
!11 = distinct !{!11, !10, !12, !13}
!12 = !{!"llvm.loop.isvectorized", i32 1}
!13 = !{!"llvm.loop.unroll.runtime.disable"}
!14 = distinct !{!14, !10}
!15 = distinct !{!15, !10}
!16 = !{!17, !17, i64 0}
!17 = !{!"_Bool", !7, i64 0}
!18 = !{i8 0, i8 2}
!19 = !{}
!20 = distinct !{!20, !10}
!21 = distinct !{!21, !10}
!22 = distinct !{!22, !10}
