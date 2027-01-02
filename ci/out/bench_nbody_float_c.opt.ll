; ModuleID = 'benchmarks/nbody_float.c'
source_filename = "benchmarks/nbody_float.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%struct.Body = type { double, double, double, double, double, double, double }

@.str = private unnamed_addr constant [6 x i8] c"%lld\0A\00", align 1

; Function Attrs: nounwind uwtable
define dso_local noundef i32 @main() local_unnamed_addr #0 {
  %1 = tail call noalias dereferenceable_or_null(5600000) ptr @malloc(i64 noundef 5600000) #8
  %2 = icmp eq ptr %1, null
  br i1 %2, label %31, label %3

3:                                                ; preds = %0, %3
  %4 = phi i64 [ %19, %3 ], [ 0, %0 ]
  %5 = phi <2 x i64> [ %20, %3 ], [ <i64 0, i64 1>, %0 ]
  %6 = add nuw nsw <2 x i64> %5, <i64 1, i64 1>
  %7 = sitofp <2 x i64> %6 to <2 x double>
  %8 = fmul <2 x double> %7, <double 1.000000e-03, double 1.000000e-03>
  %9 = fmul <2 x double> %7, <double 2.000000e-03, double 2.000000e-03>
  %10 = fmul <2 x double> %7, <double 5.000000e-04, double 5.000000e-04>
  %11 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %7, <2 x double> <double 1.000000e-04, double 1.000000e-04>, <2 x double> <double 1.000000e+00, double 1.000000e+00>)
  %12 = getelementptr inbounds %struct.Body, ptr %1, i64 %4
  %13 = shufflevector <2 x double> %8, <2 x double> %9, <4 x i32> <i32 0, i32 1, i32 2, i32 3>
  %14 = shufflevector <2 x double> %10, <2 x double> <double 1.000000e-02, double 1.000000e-02>, <4 x i32> <i32 0, i32 1, i32 2, i32 3>
  %15 = shufflevector <4 x double> %13, <4 x double> %14, <8 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7>
  %16 = shufflevector <2 x double> %11, <2 x double> poison, <4 x i32> <i32 0, i32 1, i32 poison, i32 poison>
  %17 = shufflevector <4 x double> <double -2.000000e-02, double -2.000000e-02, double 5.000000e-03, double 5.000000e-03>, <4 x double> %16, <8 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 poison, i32 poison>
  %18 = shufflevector <8 x double> %15, <8 x double> %17, <14 x i32> <i32 0, i32 2, i32 4, i32 6, i32 8, i32 10, i32 12, i32 1, i32 3, i32 5, i32 7, i32 9, i32 11, i32 13>
  store <14 x double> %18, ptr %12, align 8
  %19 = add nuw i64 %4, 2
  %20 = add <2 x i64> %5, <i64 2, i64 2>
  %21 = icmp eq i64 %19, 100000
  br i1 %21, label %22, label %3, !llvm.loop !5

22:                                               ; preds = %3
  %23 = getelementptr inbounds %struct.Body, ptr %1, i64 99998
  %24 = getelementptr inbounds %struct.Body, ptr %1, i64 99998, i32 2
  %25 = getelementptr inbounds %struct.Body, ptr %1, i64 99998, i32 3
  %26 = getelementptr inbounds %struct.Body, ptr %1, i64 99998, i32 5
  %27 = getelementptr inbounds %struct.Body, ptr %1, i64 99999
  %28 = getelementptr inbounds %struct.Body, ptr %1, i64 99999, i32 2
  %29 = getelementptr inbounds %struct.Body, ptr %1, i64 99999, i32 3
  %30 = getelementptr inbounds %struct.Body, ptr %1, i64 99999, i32 5
  br label %32

31:                                               ; preds = %0
  tail call void @abort() #9
  unreachable

32:                                               ; preds = %22, %99
  %33 = phi i64 [ %140, %99 ], [ 0, %22 ]
  br label %34

34:                                               ; preds = %34, %32
  %35 = phi i64 [ 0, %32 ], [ %97, %34 ]
  %36 = or disjoint i64 %35, 1
  %37 = getelementptr inbounds %struct.Body, ptr %1, i64 %35
  %38 = getelementptr inbounds %struct.Body, ptr %1, i64 %36
  %39 = load double, ptr %37, align 8, !tbaa !9
  %40 = load double, ptr %38, align 8, !tbaa !9
  %41 = insertelement <2 x double> poison, double %39, i64 0
  %42 = insertelement <2 x double> %41, double %40, i64 1
  %43 = getelementptr inbounds %struct.Body, ptr %1, i64 %35, i32 1
  %44 = getelementptr inbounds %struct.Body, ptr %1, i64 %36, i32 1
  %45 = load double, ptr %43, align 8, !tbaa !14
  %46 = load double, ptr %44, align 8, !tbaa !14
  %47 = insertelement <2 x double> poison, double %45, i64 0
  %48 = insertelement <2 x double> %47, double %46, i64 1
  %49 = getelementptr inbounds %struct.Body, ptr %1, i64 %35, i32 2
  %50 = getelementptr inbounds %struct.Body, ptr %1, i64 %36, i32 2
  %51 = load double, ptr %49, align 8, !tbaa !15
  %52 = load double, ptr %50, align 8, !tbaa !15
  %53 = insertelement <2 x double> poison, double %51, i64 0
  %54 = insertelement <2 x double> %53, double %52, i64 1
  %55 = fmul <2 x double> %48, %48
  %56 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %42, <2 x double> %42, <2 x double> %55)
  %57 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %54, <2 x double> %54, <2 x double> %56)
  %58 = fadd <2 x double> %57, <double 1.000000e+00, double 1.000000e+00>
  %59 = tail call <2 x double> @llvm.sqrt.v2f64(<2 x double> %58)
  %60 = fdiv <2 x double> <double 1.000000e-02, double 1.000000e-02>, %59
  %61 = getelementptr inbounds %struct.Body, ptr %1, i64 %35, i32 3
  %62 = getelementptr inbounds %struct.Body, ptr %1, i64 %36, i32 3
  %63 = load double, ptr %61, align 8, !tbaa !16
  %64 = load double, ptr %62, align 8, !tbaa !16
  %65 = insertelement <2 x double> poison, double %63, i64 0
  %66 = insertelement <2 x double> %65, double %64, i64 1
  %67 = fneg <2 x double> %42
  %68 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %67, <2 x double> %60, <2 x double> %66)
  %69 = extractelement <2 x double> %68, i64 0
  store double %69, ptr %61, align 8, !tbaa !16
  %70 = getelementptr inbounds %struct.Body, ptr %1, i64 %35, i32 4
  %71 = getelementptr inbounds %struct.Body, ptr %1, i64 %36, i32 4
  %72 = load double, ptr %70, align 8, !tbaa !17
  %73 = load double, ptr %71, align 8, !tbaa !17
  %74 = insertelement <2 x double> poison, double %72, i64 0
  %75 = insertelement <2 x double> %74, double %73, i64 1
  %76 = fneg <2 x double> %48
  %77 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %76, <2 x double> %60, <2 x double> %75)
  %78 = extractelement <2 x double> %77, i64 0
  store double %78, ptr %70, align 8, !tbaa !17
  %79 = getelementptr inbounds %struct.Body, ptr %1, i64 %35, i32 5
  %80 = getelementptr inbounds %struct.Body, ptr %1, i64 %36, i32 5
  %81 = load double, ptr %79, align 8, !tbaa !18
  %82 = load double, ptr %80, align 8, !tbaa !18
  %83 = insertelement <2 x double> poison, double %81, i64 0
  %84 = insertelement <2 x double> %83, double %82, i64 1
  %85 = fneg <2 x double> %54
  %86 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %85, <2 x double> %60, <2 x double> %84)
  %87 = extractelement <2 x double> %86, i64 0
  store double %87, ptr %79, align 8, !tbaa !18
  %88 = shufflevector <2 x double> %77, <2 x double> %86, <2 x i32> <i32 1, i32 3>
  store <2 x double> %88, ptr %71, align 8, !tbaa !19
  %89 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %68, <2 x double> <double 1.000000e-02, double 1.000000e-02>, <2 x double> %42)
  %90 = extractelement <2 x double> %89, i64 0
  store double %90, ptr %37, align 8, !tbaa !9
  %91 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %77, <2 x double> <double 1.000000e-02, double 1.000000e-02>, <2 x double> %48)
  %92 = extractelement <2 x double> %91, i64 0
  store double %92, ptr %43, align 8, !tbaa !14
  %93 = shufflevector <2 x double> %89, <2 x double> %91, <2 x i32> <i32 1, i32 3>
  store <2 x double> %93, ptr %38, align 8, !tbaa !19
  %94 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %86, <2 x double> <double 1.000000e-02, double 1.000000e-02>, <2 x double> %54)
  %95 = extractelement <2 x double> %94, i64 0
  store double %95, ptr %49, align 8, !tbaa !15
  %96 = shufflevector <2 x double> %94, <2 x double> %68, <2 x i32> <i32 1, i32 3>
  store <2 x double> %96, ptr %50, align 8, !tbaa !19
  %97 = add nuw i64 %35, 2
  %98 = icmp eq i64 %97, 99998
  br i1 %98, label %99, label %34, !llvm.loop !20

99:                                               ; preds = %34
  %100 = load double, ptr %24, align 8, !tbaa !15
  %101 = load double, ptr %26, align 8, !tbaa !18
  %102 = fneg double %100
  %103 = load <2 x double>, ptr %23, align 8, !tbaa !19
  %104 = fmul <2 x double> %103, %103
  %105 = extractelement <2 x double> %104, i64 1
  %106 = extractelement <2 x double> %103, i64 0
  %107 = tail call double @llvm.fmuladd.f64(double %106, double %106, double %105)
  %108 = tail call double @llvm.fmuladd.f64(double %100, double %100, double %107)
  %109 = fadd double %108, 1.000000e+00
  %110 = tail call double @llvm.sqrt.f64(double %109)
  %111 = fdiv double 1.000000e-02, %110
  %112 = load <2 x double>, ptr %25, align 8, !tbaa !19
  %113 = fneg <2 x double> %103
  %114 = insertelement <2 x double> poison, double %111, i64 0
  %115 = shufflevector <2 x double> %114, <2 x double> poison, <2 x i32> zeroinitializer
  %116 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %113, <2 x double> %115, <2 x double> %112)
  store <2 x double> %116, ptr %25, align 8, !tbaa !19
  %117 = tail call double @llvm.fmuladd.f64(double %102, double %111, double %101)
  store double %117, ptr %26, align 8, !tbaa !18
  %118 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %116, <2 x double> <double 1.000000e-02, double 1.000000e-02>, <2 x double> %103)
  store <2 x double> %118, ptr %23, align 8, !tbaa !19
  %119 = tail call double @llvm.fmuladd.f64(double %117, double 1.000000e-02, double %100)
  store double %119, ptr %24, align 8, !tbaa !15
  %120 = load double, ptr %28, align 8, !tbaa !15
  %121 = load double, ptr %30, align 8, !tbaa !18
  %122 = fneg double %120
  %123 = load <2 x double>, ptr %27, align 8, !tbaa !19
  %124 = fmul <2 x double> %123, %123
  %125 = extractelement <2 x double> %124, i64 1
  %126 = extractelement <2 x double> %123, i64 0
  %127 = tail call double @llvm.fmuladd.f64(double %126, double %126, double %125)
  %128 = tail call double @llvm.fmuladd.f64(double %120, double %120, double %127)
  %129 = fadd double %128, 1.000000e+00
  %130 = tail call double @llvm.sqrt.f64(double %129)
  %131 = fdiv double 1.000000e-02, %130
  %132 = load <2 x double>, ptr %29, align 8, !tbaa !19
  %133 = fneg <2 x double> %123
  %134 = insertelement <2 x double> poison, double %131, i64 0
  %135 = shufflevector <2 x double> %134, <2 x double> poison, <2 x i32> zeroinitializer
  %136 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %133, <2 x double> %135, <2 x double> %132)
  store <2 x double> %136, ptr %29, align 8, !tbaa !19
  %137 = tail call double @llvm.fmuladd.f64(double %122, double %131, double %121)
  store double %137, ptr %30, align 8, !tbaa !18
  %138 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %136, <2 x double> <double 1.000000e-02, double 1.000000e-02>, <2 x double> %123)
  store <2 x double> %138, ptr %27, align 8, !tbaa !19
  %139 = tail call double @llvm.fmuladd.f64(double %137, double 1.000000e-02, double %120)
  store double %139, ptr %28, align 8, !tbaa !15
  %140 = add nuw nsw i64 %33, 1
  %141 = icmp eq i64 %140, 60
  br i1 %141, label %142, label %32, !llvm.loop !21

142:                                              ; preds = %99, %142
  %143 = phi i64 [ %159, %142 ], [ 0, %99 ]
  %144 = phi double [ %158, %142 ], [ 0.000000e+00, %99 ]
  %145 = getelementptr inbounds %struct.Body, ptr %1, i64 %143, i32 6
  %146 = load double, ptr %145, align 8, !tbaa !22
  %147 = fmul double %146, 5.000000e-01
  %148 = getelementptr inbounds %struct.Body, ptr %1, i64 %143, i32 3
  %149 = load double, ptr %148, align 8, !tbaa !16
  %150 = getelementptr inbounds %struct.Body, ptr %1, i64 %143, i32 4
  %151 = load double, ptr %150, align 8, !tbaa !17
  %152 = fmul double %151, %151
  %153 = tail call double @llvm.fmuladd.f64(double %149, double %149, double %152)
  %154 = getelementptr inbounds %struct.Body, ptr %1, i64 %143, i32 5
  %155 = load double, ptr %154, align 8, !tbaa !18
  %156 = tail call double @llvm.fmuladd.f64(double %155, double %155, double %153)
  %157 = fmul double %147, %156
  %158 = fadd double %144, %157
  %159 = add nuw nsw i64 %143, 1
  %160 = icmp eq i64 %159, 100000
  br i1 %160, label %161, label %142, !llvm.loop !23

161:                                              ; preds = %142
  tail call void @free(ptr noundef nonnull %1) #10
  %162 = fmul double %158, 1.000000e+02
  %163 = fptosi double %162 to i64
  %164 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i64 noundef %163)
  %165 = tail call noalias dereferenceable_or_null(3584) ptr @malloc(i64 noundef 3584) #8
  %166 = icmp eq ptr %165, null
  br i1 %166, label %167, label %168

167:                                              ; preds = %161
  tail call void @abort() #9
  unreachable

168:                                              ; preds = %161, %168
  %169 = phi i64 [ %181, %168 ], [ 0, %161 ]
  %170 = or disjoint i64 %169, 1
  %171 = sitofp i64 %170 to double
  %172 = getelementptr inbounds %struct.Body, ptr %165, i64 %169
  %173 = fmul double %171, 3.000000e-02
  %174 = tail call double @llvm.fmuladd.f64(double %171, double 1.000000e-02, double 5.000000e-01)
  %175 = insertelement <2 x double> poison, double %171, i64 0
  %176 = shufflevector <2 x double> %175, <2 x double> poison, <2 x i32> zeroinitializer
  %177 = fmul <2 x double> %176, <double 1.000000e-01, double -7.000000e-02>
  store <2 x double> %177, ptr %172, align 8
  %178 = getelementptr inbounds i8, ptr %172, i64 16
  store double %173, ptr %178, align 8, !tbaa.struct !24
  %179 = getelementptr inbounds i8, ptr %172, i64 24
  %180 = getelementptr inbounds i8, ptr %172, i64 48
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(24) %179, i8 0, i64 24, i1 false)
  store double %174, ptr %180, align 8, !tbaa.struct !25
  %181 = add nuw nsw i64 %169, 2
  %182 = sitofp i64 %181 to double
  %183 = getelementptr inbounds %struct.Body, ptr %165, i64 %170
  %184 = fmul double %182, 3.000000e-02
  %185 = tail call double @llvm.fmuladd.f64(double %182, double 1.000000e-02, double 5.000000e-01)
  %186 = insertelement <2 x double> poison, double %182, i64 0
  %187 = shufflevector <2 x double> %186, <2 x double> poison, <2 x i32> zeroinitializer
  %188 = fmul <2 x double> %187, <double 1.000000e-01, double -7.000000e-02>
  store <2 x double> %188, ptr %183, align 8
  %189 = getelementptr inbounds i8, ptr %183, i64 16
  store double %184, ptr %189, align 8, !tbaa.struct !24
  %190 = getelementptr inbounds i8, ptr %183, i64 24
  %191 = getelementptr inbounds i8, ptr %183, i64 48
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(24) %190, i8 0, i64 24, i1 false)
  store double %185, ptr %191, align 8, !tbaa.struct !25
  %192 = icmp eq i64 %181, 64
  br i1 %192, label %193, label %168, !llvm.loop !26

193:                                              ; preds = %168, %238
  %194 = phi i64 [ %239, %238 ], [ 0, %168 ]
  br label %195

195:                                              ; preds = %201, %193
  %196 = phi i64 [ 0, %193 ], [ %208, %201 ]
  %197 = getelementptr inbounds %struct.Body, ptr %165, i64 %196
  %198 = load <2 x double>, ptr %197, align 8, !tbaa !19
  %199 = getelementptr inbounds %struct.Body, ptr %165, i64 %196, i32 2
  %200 = load double, ptr %199, align 8, !tbaa !15
  br label %210

201:                                              ; preds = %210
  %202 = getelementptr inbounds %struct.Body, ptr %165, i64 %196, i32 3
  %203 = load <2 x double>, ptr %202, align 8, !tbaa !19
  %204 = fadd <2 x double> %234, %203
  store <2 x double> %204, ptr %202, align 8, !tbaa !19
  %205 = getelementptr inbounds %struct.Body, ptr %165, i64 %196, i32 5
  %206 = load double, ptr %205, align 8, !tbaa !18
  %207 = fadd double %235, %206
  store double %207, ptr %205, align 8, !tbaa !18
  %208 = add nuw nsw i64 %196, 1
  %209 = icmp eq i64 %208, 64
  br i1 %209, label %241, label %195, !llvm.loop !27

210:                                              ; preds = %210, %195
  %211 = phi i64 [ 0, %195 ], [ %236, %210 ]
  %212 = phi double [ 0.000000e+00, %195 ], [ %235, %210 ]
  %213 = phi <2 x double> [ zeroinitializer, %195 ], [ %234, %210 ]
  %214 = getelementptr inbounds %struct.Body, ptr %165, i64 %211
  %215 = load <2 x double>, ptr %214, align 8, !tbaa !19
  %216 = fsub <2 x double> %215, %198
  %217 = getelementptr inbounds %struct.Body, ptr %165, i64 %211, i32 2
  %218 = load double, ptr %217, align 8, !tbaa !15
  %219 = fsub double %218, %200
  %220 = fmul <2 x double> %216, %216
  %221 = extractelement <2 x double> %220, i64 1
  %222 = extractelement <2 x double> %216, i64 0
  %223 = tail call double @llvm.fmuladd.f64(double %222, double %222, double %221)
  %224 = tail call double @llvm.fmuladd.f64(double %219, double %219, double %223)
  %225 = fadd double %224, 5.000000e-02
  %226 = getelementptr inbounds %struct.Body, ptr %165, i64 %211, i32 6
  %227 = load double, ptr %226, align 8, !tbaa !22
  %228 = fmul double %227, 5.000000e-03
  %229 = tail call double @llvm.sqrt.f64(double %225)
  %230 = fmul double %225, %229
  %231 = fdiv double %228, %230
  %232 = insertelement <2 x double> poison, double %231, i64 0
  %233 = shufflevector <2 x double> %232, <2 x double> poison, <2 x i32> zeroinitializer
  %234 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %216, <2 x double> %233, <2 x double> %213)
  %235 = tail call double @llvm.fmuladd.f64(double %219, double %231, double %212)
  %236 = add nuw nsw i64 %211, 1
  %237 = icmp eq i64 %236, 64
  br i1 %237, label %201, label %210, !llvm.loop !28

238:                                              ; preds = %241
  %239 = add nuw nsw i64 %194, 1
  %240 = icmp eq i64 %239, 2000
  br i1 %240, label %255, label %193, !llvm.loop !29

241:                                              ; preds = %201, %241
  %242 = phi i64 [ %253, %241 ], [ 0, %201 ]
  %243 = getelementptr inbounds %struct.Body, ptr %165, i64 %242
  %244 = getelementptr inbounds %struct.Body, ptr %165, i64 %242, i32 3
  %245 = load <2 x double>, ptr %244, align 8, !tbaa !19
  %246 = load <2 x double>, ptr %243, align 8, !tbaa !19
  %247 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %245, <2 x double> <double 5.000000e-03, double 5.000000e-03>, <2 x double> %246)
  store <2 x double> %247, ptr %243, align 8, !tbaa !19
  %248 = getelementptr inbounds %struct.Body, ptr %165, i64 %242, i32 5
  %249 = load double, ptr %248, align 8, !tbaa !18
  %250 = getelementptr inbounds %struct.Body, ptr %165, i64 %242, i32 2
  %251 = load double, ptr %250, align 8, !tbaa !15
  %252 = tail call double @llvm.fmuladd.f64(double %249, double 5.000000e-03, double %251)
  store double %252, ptr %250, align 8, !tbaa !15
  %253 = add nuw nsw i64 %242, 1
  %254 = icmp eq i64 %253, 64
  br i1 %254, label %238, label %241, !llvm.loop !30

255:                                              ; preds = %238, %255
  %256 = phi i64 [ %272, %255 ], [ 0, %238 ]
  %257 = phi double [ %271, %255 ], [ 0.000000e+00, %238 ]
  %258 = getelementptr inbounds %struct.Body, ptr %165, i64 %256, i32 6
  %259 = load double, ptr %258, align 8, !tbaa !22
  %260 = fmul double %259, 5.000000e-01
  %261 = getelementptr inbounds %struct.Body, ptr %165, i64 %256, i32 3
  %262 = load double, ptr %261, align 8, !tbaa !16
  %263 = getelementptr inbounds %struct.Body, ptr %165, i64 %256, i32 4
  %264 = load double, ptr %263, align 8, !tbaa !17
  %265 = fmul double %264, %264
  %266 = tail call double @llvm.fmuladd.f64(double %262, double %262, double %265)
  %267 = getelementptr inbounds %struct.Body, ptr %165, i64 %256, i32 5
  %268 = load double, ptr %267, align 8, !tbaa !18
  %269 = tail call double @llvm.fmuladd.f64(double %268, double %268, double %266)
  %270 = fmul double %260, %269
  %271 = fadd double %257, %270
  %272 = add nuw nsw i64 %256, 1
  %273 = icmp eq i64 %272, 64
  br i1 %273, label %274, label %255, !llvm.loop !31

274:                                              ; preds = %255
  tail call void @free(ptr noundef nonnull %165) #10
  %275 = fmul double %271, 1.000000e+04
  %276 = fptosi double %275 to i64
  %277 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i64 noundef %276)
  ret i32 0
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #1

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #2

; Function Attrs: noreturn nounwind
declare void @abort() local_unnamed_addr #3

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.fmuladd.f64(double, double, double) #4

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #5

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.sqrt.f64(double) #6

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #7

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x double> @llvm.fmuladd.v2f64(<2 x double>, <2 x double>, <2 x double>) #6

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x double> @llvm.sqrt.v2f64(<2 x double>) #6

attributes #0 = { nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #2 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #3 = { noreturn nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #4 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #5 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #6 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #7 = { nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #8 = { nounwind allocsize(0) }
attributes #9 = { noreturn nounwind }
attributes #10 = { nounwind }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"Ubuntu clang version 18.1.3 (1ubuntu1)"}
!5 = distinct !{!5, !6, !7, !8}
!6 = !{!"llvm.loop.mustprogress"}
!7 = !{!"llvm.loop.isvectorized", i32 1}
!8 = !{!"llvm.loop.unroll.runtime.disable"}
!9 = !{!10, !11, i64 0}
!10 = !{!"", !11, i64 0, !11, i64 8, !11, i64 16, !11, i64 24, !11, i64 32, !11, i64 40, !11, i64 48}
!11 = !{!"double", !12, i64 0}
!12 = !{!"omnipotent char", !13, i64 0}
!13 = !{!"Simple C/C++ TBAA"}
!14 = !{!10, !11, i64 8}
!15 = !{!10, !11, i64 16}
!16 = !{!10, !11, i64 24}
!17 = !{!10, !11, i64 32}
!18 = !{!10, !11, i64 40}
!19 = !{!11, !11, i64 0}
!20 = distinct !{!20, !6, !7, !8}
!21 = distinct !{!21, !6}
!22 = !{!10, !11, i64 48}
!23 = distinct !{!23, !6}
!24 = !{i64 0, i64 8, !19, i64 8, i64 8, !19, i64 16, i64 8, !19, i64 24, i64 8, !19, i64 32, i64 8, !19}
!25 = !{i64 0, i64 8, !19}
!26 = distinct !{!26, !6}
!27 = distinct !{!27, !6}
!28 = distinct !{!28, !6}
!29 = distinct !{!29, !6}
!30 = distinct !{!30, !6}
!31 = distinct !{!31, !6}
