; ModuleID = 'benchmarks/composite.c'
source_filename = "benchmarks/composite.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%struct.Body = type { i64, i64, i64, i64, i64, i64 }

@.str = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1
@.str.1 = private unnamed_addr constant [7 x i8] c"alpha0\00", align 1
@.str.2 = private unnamed_addr constant [7 x i8] c"beta99\00", align 1
@.str.3 = private unnamed_addr constant [4 x i8] c"id_\00", align 1
@.str.4 = private unnamed_addr constant [13 x i8] c"payload_v2_a\00", align 1
@.str.5 = private unnamed_addr constant [13 x i8] c"other_kind_b\00", align 1
@.str.6 = private unnamed_addr constant [15 x i8] c"packet_header_\00", align 1
@.str.7 = private unnamed_addr constant [10 x i8] c"id_alpha0\00", align 1
@.str.8 = private unnamed_addr constant [27 x i8] c"packet_header_payload_v2_a\00", align 1
@.str.9 = private unnamed_addr constant [27 x i8] c"packet_header_never_match!\00", align 1

; Function Attrs: nounwind uwtable
define dso_local noundef i32 @main() local_unnamed_addr #0 {
  %1 = tail call noalias dereferenceable_or_null(4800000) ptr @malloc(i64 noundef 4800000) #8
  %2 = icmp eq ptr %1, null
  br i1 %2, label %3, label %4

3:                                                ; preds = %0
  tail call void @abort() #9
  unreachable

4:                                                ; preds = %0, %4
  %5 = phi i64 [ %25, %4 ], [ 0, %0 ]
  %6 = mul nuw nsw i64 %5, 3
  %7 = getelementptr inbounds %struct.Body, ptr %1, i64 %5
  store i64 %6, ptr %7, align 8, !tbaa !5
  %8 = mul nuw nsw i64 %5, 5
  %9 = getelementptr inbounds %struct.Body, ptr %1, i64 %5, i32 1
  store i64 %8, ptr %9, align 8, !tbaa !10
  %10 = mul nuw nsw i64 %5, 7
  %11 = getelementptr inbounds %struct.Body, ptr %1, i64 %5, i32 2
  store i64 %10, ptr %11, align 8, !tbaa !11
  %12 = trunc i64 %5 to i32
  %13 = urem i32 %12, 7
  %14 = add nuw nsw i32 %13, 1
  %15 = zext nneg i32 %14 to i64
  %16 = getelementptr inbounds %struct.Body, ptr %1, i64 %5, i32 3
  store i64 %15, ptr %16, align 8, !tbaa !12
  %17 = urem i32 %12, 5
  %18 = add nuw nsw i32 %17, 1
  %19 = zext nneg i32 %18 to i64
  %20 = getelementptr inbounds %struct.Body, ptr %1, i64 %5, i32 4
  store i64 %19, ptr %20, align 8, !tbaa !13
  %21 = urem i32 %12, 3
  %22 = add nuw nsw i32 %21, 1
  %23 = zext nneg i32 %22 to i64
  %24 = getelementptr inbounds %struct.Body, ptr %1, i64 %5, i32 5
  store i64 %23, ptr %24, align 8, !tbaa !14
  %25 = add nuw nsw i64 %5, 1
  %26 = icmp eq i64 %25, 100000
  br i1 %26, label %27, label %4, !llvm.loop !15

27:                                               ; preds = %4, %53
  %28 = phi i64 [ %54, %53 ], [ 0, %4 ]
  %29 = trunc i64 %28 to i8
  %30 = urem i8 %29, 3
  br label %31

31:                                               ; preds = %31, %27
  %32 = phi i64 [ 0, %27 ], [ %48, %31 ]
  %33 = getelementptr inbounds %struct.Body, ptr %1, i64 %32
  %34 = getelementptr inbounds %struct.Body, ptr %1, i64 %32, i32 3
  %35 = load <2 x i64>, ptr %34, align 8, !tbaa !17
  %36 = load <2 x i64>, ptr %33, align 8, !tbaa !17
  %37 = add nsw <2 x i64> %36, %35
  %38 = sub nsw <2 x i64> %36, %35
  %39 = shufflevector <2 x i64> %37, <2 x i64> %38, <2 x i32> <i32 0, i32 3>
  store <2 x i64> %39, ptr %33, align 8, !tbaa !17
  %40 = or disjoint i64 %32, 1
  %41 = getelementptr inbounds %struct.Body, ptr %1, i64 %40
  %42 = getelementptr inbounds %struct.Body, ptr %1, i64 %40, i32 3
  %43 = load <2 x i64>, ptr %42, align 8, !tbaa !17
  %44 = load <2 x i64>, ptr %41, align 8, !tbaa !17
  %45 = add nsw <2 x i64> %44, %43
  %46 = sub nsw <2 x i64> %44, %43
  %47 = shufflevector <2 x i64> %45, <2 x i64> %46, <2 x i32> <i32 0, i32 3>
  store <2 x i64> %47, ptr %41, align 8, !tbaa !17
  %48 = add nuw nsw i64 %32, 2
  %49 = icmp eq i64 %48, 100000
  br i1 %49, label %50, label %31, !llvm.loop !18

50:                                               ; preds = %31
  %51 = zext nneg i8 %30 to i64
  %52 = add nsw i64 %51, -1
  br label %56

53:                                               ; preds = %56
  %54 = add nuw nsw i64 %28, 1
  %55 = icmp eq i64 %54, 120
  br i1 %55, label %73, label %27, !llvm.loop !19

56:                                               ; preds = %56, %50
  %57 = phi i64 [ 0, %50 ], [ %71, %56 ]
  %58 = getelementptr inbounds %struct.Body, ptr %1, i64 %57, i32 5
  %59 = load i64, ptr %58, align 8, !tbaa !14
  %60 = add nsw i64 %52, %59
  %61 = getelementptr inbounds %struct.Body, ptr %1, i64 %57, i32 2
  %62 = load i64, ptr %61, align 8, !tbaa !11
  %63 = add nsw i64 %60, %62
  store i64 %63, ptr %61, align 8, !tbaa !11
  %64 = or disjoint i64 %57, 8
  %65 = getelementptr inbounds %struct.Body, ptr %1, i64 %64, i32 5
  %66 = load i64, ptr %65, align 8, !tbaa !14
  %67 = add nsw i64 %52, %66
  %68 = getelementptr inbounds %struct.Body, ptr %1, i64 %64, i32 2
  %69 = load i64, ptr %68, align 8, !tbaa !11
  %70 = add nsw i64 %67, %69
  store i64 %70, ptr %68, align 8, !tbaa !11
  %71 = add nuw nsw i64 %57, 16
  %72 = icmp ult i64 %64, 99992
  br i1 %72, label %56, label %53, !llvm.loop !20

73:                                               ; preds = %53, %73
  %74 = phi i64 [ %86, %73 ], [ 0, %53 ]
  %75 = phi i64 [ %85, %73 ], [ 0, %53 ]
  %76 = getelementptr inbounds %struct.Body, ptr %1, i64 %74
  %77 = load i64, ptr %76, align 8, !tbaa !5
  %78 = add nsw i64 %77, %75
  %79 = getelementptr inbounds %struct.Body, ptr %1, i64 %74, i32 1
  %80 = load i64, ptr %79, align 8, !tbaa !10
  %81 = add nsw i64 %78, %80
  %82 = getelementptr inbounds %struct.Body, ptr %1, i64 %74, i32 2
  %83 = load i64, ptr %82, align 8, !tbaa !11
  %84 = add nsw i64 %81, %83
  %85 = srem i64 %84, 1000000007
  %86 = add nuw nsw i64 %74, 1
  %87 = icmp eq i64 %86, 100000
  br i1 %87, label %88, label %73, !llvm.loop !21

88:                                               ; preds = %73
  tail call void @free(ptr noundef nonnull %1) #10
  %89 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i64 noundef %85)
  br label %90

90:                                               ; preds = %138, %88
  %91 = phi i64 [ 0, %88 ], [ %157, %138 ]
  %92 = phi i64 [ 0, %88 ], [ %158, %138 ]
  %93 = and i64 %92, 15
  %94 = add nuw nsw i64 %93, 255
  %95 = lshr i64 %94, 2
  %96 = add nuw nsw i64 %95, 1
  %97 = and i64 %92, 15
  %98 = or disjoint i64 %97, 256
  %99 = tail call noalias ptr @calloc(i64 noundef %98, i64 noundef 8) #11
  %100 = icmp eq ptr %99, null
  br i1 %100, label %104, label %101

101:                                              ; preds = %90
  %102 = and i64 %96, 3
  %103 = and i64 %96, 252
  br label %160

104:                                              ; preds = %90
  tail call void @abort() #9
  unreachable

105:                                              ; preds = %160
  %106 = icmp eq i64 %102, 0
  br i1 %106, label %116, label %107

107:                                              ; preds = %105, %107
  %108 = phi i64 [ %113, %107 ], [ %178, %105 ]
  %109 = phi i64 [ %114, %107 ], [ 0, %105 ]
  %110 = mul nuw nsw i64 %108, 3
  %111 = add nuw nsw i64 %110, %92
  %112 = getelementptr inbounds i64, ptr %99, i64 %108
  store i64 %111, ptr %112, align 8, !tbaa !17
  %113 = add nuw nsw i64 %108, 4
  %114 = add i64 %109, 1
  %115 = icmp eq i64 %114, %102
  br i1 %115, label %116, label %107, !llvm.loop !22

116:                                              ; preds = %107, %105
  %117 = mul nuw nsw i64 %92, 7
  %118 = urem i64 %117, %98
  %119 = load i64, ptr %99, align 8, !tbaa !17
  %120 = getelementptr inbounds i64, ptr %99, i64 %118
  %121 = load i64, ptr %120, align 8, !tbaa !17
  %122 = add nsw i64 %121, %119
  %123 = getelementptr i64, ptr %99, i64 %97
  %124 = getelementptr i64, ptr %123, i64 255
  %125 = load i64, ptr %124, align 8, !tbaa !17
  %126 = add nsw i64 %122, %125
  %127 = tail call noalias dereferenceable_or_null(10) ptr @malloc(i64 noundef 10) #8
  %128 = icmp eq ptr %127, null
  br i1 %128, label %129, label %130

129:                                              ; preds = %116
  tail call void @abort() #9
  unreachable

130:                                              ; preds = %116
  %131 = and i64 %92, 1
  %132 = icmp eq i64 %131, 0
  %133 = select i1 %132, ptr @.str.1, ptr @.str.2
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(3) %127, ptr noundef nonnull align 1 dereferenceable(3) @.str.3, i64 3, i1 false)
  %134 = getelementptr inbounds i8, ptr %127, i64 3
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(7) %134, ptr noundef nonnull align 1 dereferenceable(7) %133, i64 7, i1 false)
  %135 = tail call noalias dereferenceable_or_null(27) ptr @malloc(i64 noundef 27) #8
  %136 = icmp eq ptr %135, null
  br i1 %136, label %137, label %138

137:                                              ; preds = %130
  tail call void @abort() #9
  unreachable

138:                                              ; preds = %130
  %139 = and i64 %92, 3
  %140 = icmp eq i64 %139, 0
  %141 = select i1 %140, ptr @.str.4, ptr @.str.5
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(14) %135, ptr noundef nonnull align 1 dereferenceable(14) @.str.6, i64 14, i1 false)
  %142 = getelementptr inbounds i8, ptr %135, i64 14
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(13) %142, ptr noundef nonnull align 1 dereferenceable(13) %141, i64 13, i1 false)
  %143 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %127, ptr noundef nonnull dereferenceable(10) @.str.7) #12
  %144 = icmp eq i32 %143, 0
  %145 = add nsw i64 %126, 17
  %146 = select i1 %144, i64 %145, i64 %126
  %147 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %135, ptr noundef nonnull dereferenceable(27) @.str.8) #12
  %148 = icmp eq i32 %147, 0
  %149 = add nsw i64 %146, 43
  %150 = select i1 %148, i64 %149, i64 %146
  %151 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %135, ptr noundef nonnull dereferenceable(27) @.str.9) #12
  %152 = icmp eq i32 %151, 0
  %153 = add nsw i64 %150, 99
  %154 = select i1 %152, i64 %153, i64 %150
  %155 = add nsw i64 %91, 35
  %156 = add i64 %155, %154
  %157 = srem i64 %156, 1000000007
  tail call void @free(ptr noundef nonnull %135) #10
  tail call void @free(ptr noundef nonnull %127) #10
  tail call void @free(ptr noundef nonnull %99) #10
  %158 = add nuw nsw i64 %92, 1
  %159 = icmp eq i64 %158, 40000
  br i1 %159, label %181, label %90, !llvm.loop !24

160:                                              ; preds = %160, %101
  %161 = phi i64 [ 0, %101 ], [ %178, %160 ]
  %162 = phi i64 [ 0, %101 ], [ %179, %160 ]
  %163 = mul nuw nsw i64 %161, 3
  %164 = add nuw nsw i64 %163, %92
  %165 = getelementptr inbounds i64, ptr %99, i64 %161
  store i64 %164, ptr %165, align 8, !tbaa !17
  %166 = or disjoint i64 %161, 4
  %167 = mul nuw nsw i64 %166, 3
  %168 = add nuw nsw i64 %167, %92
  %169 = getelementptr inbounds i64, ptr %99, i64 %166
  store i64 %168, ptr %169, align 8, !tbaa !17
  %170 = or disjoint i64 %161, 8
  %171 = mul nuw nsw i64 %170, 3
  %172 = add nuw nsw i64 %171, %92
  %173 = getelementptr inbounds i64, ptr %99, i64 %170
  store i64 %172, ptr %173, align 8, !tbaa !17
  %174 = or disjoint i64 %161, 12
  %175 = mul nuw nsw i64 %174, 3
  %176 = add nuw nsw i64 %175, %92
  %177 = getelementptr inbounds i64, ptr %99, i64 %174
  store i64 %176, ptr %177, align 8, !tbaa !17
  %178 = add nuw nsw i64 %161, 16
  %179 = add nuw nsw i64 %162, 4
  %180 = icmp eq i64 %179, %103
  br i1 %180, label %105, label %160, !llvm.loop !25

181:                                              ; preds = %138
  %182 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i64 noundef %157)
  ret i32 0
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #1

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #2

; Function Attrs: noreturn nounwind
declare void @abort() local_unnamed_addr #3

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #4

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @calloc(i64 noundef, i64 noundef) local_unnamed_addr #5

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare i32 @strcmp(ptr nocapture noundef, ptr nocapture noundef) local_unnamed_addr #6

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #7

attributes #0 = { nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #2 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #3 = { noreturn nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #4 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #5 = { mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #6 = { mustprogress nofree nounwind willreturn memory(argmem: read) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #7 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #8 = { nounwind allocsize(0) }
attributes #9 = { noreturn nounwind }
attributes #10 = { nounwind }
attributes #11 = { nounwind allocsize(0,1) }
attributes #12 = { nounwind willreturn memory(read) }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"Ubuntu clang version 18.1.3 (1ubuntu1)"}
!5 = !{!6, !7, i64 0}
!6 = !{!"", !7, i64 0, !7, i64 8, !7, i64 16, !7, i64 24, !7, i64 32, !7, i64 40}
!7 = !{!"long", !8, i64 0}
!8 = !{!"omnipotent char", !9, i64 0}
!9 = !{!"Simple C/C++ TBAA"}
!10 = !{!6, !7, i64 8}
!11 = !{!6, !7, i64 16}
!12 = !{!6, !7, i64 24}
!13 = !{!6, !7, i64 32}
!14 = !{!6, !7, i64 40}
!15 = distinct !{!15, !16}
!16 = !{!"llvm.loop.mustprogress"}
!17 = !{!7, !7, i64 0}
!18 = distinct !{!18, !16}
!19 = distinct !{!19, !16}
!20 = distinct !{!20, !16}
!21 = distinct !{!21, !16}
!22 = distinct !{!22, !23}
!23 = !{!"llvm.loop.unroll.disable"}
!24 = distinct !{!24, !16}
!25 = distinct !{!25, !16}
