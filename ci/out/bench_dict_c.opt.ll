; ModuleID = 'benchmarks/dict_bench.c'
source_filename = "benchmarks/dict_bench.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%struct.StrMap = type { ptr, i64, i64 }
%struct.IntMap = type { ptr, i64, i64, i64 }
%struct.StrEntry = type { ptr, i64, i8 }
%struct.IntEntry = type { i64, i64, i8 }

@.str = private unnamed_addr constant [7 x i8] c"tok_%d\00", align 1
@.str.1 = private unnamed_addr constant [20 x i8] c"identifier_token_%d\00", align 1
@.str.2 = private unnamed_addr constant [18 x i8] c"missing_token_xyz\00", align 1
@.str.3 = private unnamed_addr constant [9 x i8] c"%ld\0A%ld\0A\00", align 1

; Function Attrs: nounwind uwtable
define dso_local noundef i32 @main() local_unnamed_addr #0 {
  %1 = alloca [1024 x ptr], align 16
  %2 = alloca %struct.StrMap, align 8
  %3 = alloca %struct.IntMap, align 8
  call void @llvm.lifetime.start.p0(i64 8192, ptr nonnull %1) #10
  br label %7

4:                                                ; preds = %7
  %5 = getelementptr inbounds %struct.StrMap, ptr %2, i64 0, i32 1
  %6 = getelementptr inbounds %struct.StrMap, ptr %2, i64 0, i32 2
  br label %22

7:                                                ; preds = %0, %7
  %8 = phi i64 [ 0, %0 ], [ %16, %7 ]
  %9 = tail call noalias dereferenceable_or_null(32) ptr @malloc(i64 noundef 32) #11
  %10 = getelementptr inbounds [1024 x ptr], ptr %1, i64 0, i64 %8
  store ptr %9, ptr %10, align 8, !tbaa !5
  %11 = trunc i64 %8 to i32
  %12 = and i32 %11, 1
  %13 = icmp eq i32 %12, 0
  %14 = select i1 %13, ptr @.str, ptr @.str.1
  %15 = tail call i32 (ptr, ptr, ...) @sprintf(ptr noundef nonnull dereferenceable(1) %9, ptr noundef nonnull dereferenceable(1) %14, i32 noundef %11) #10
  %16 = add nuw nsw i64 %8, 1
  %17 = icmp eq i64 %16, 1024
  br i1 %17, label %4, label %7, !llvm.loop !9

18:                                               ; preds = %157
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %3) #10
  %19 = getelementptr inbounds %struct.IntMap, ptr %3, i64 0, i32 1
  store i64 8, ptr %19, align 8, !tbaa !11
  %20 = getelementptr inbounds %struct.IntMap, ptr %3, i64 0, i32 2
  %21 = tail call noalias dereferenceable_or_null(192) ptr @calloc(i64 noundef 8, i64 noundef 24) #12
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %20, i8 0, i64 16, i1 false)
  store ptr %21, ptr %3, align 8, !tbaa !14
  br label %208

22:                                               ; preds = %4, %157
  %23 = phi i64 [ 0, %4 ], [ %158, %157 ]
  %24 = phi i64 [ 0, %4 ], [ %159, %157 ]
  call void @llvm.lifetime.start.p0(i64 24, ptr nonnull %2) #10
  store i64 8, ptr %5, align 8, !tbaa !15
  store i64 0, ptr %6, align 8, !tbaa !17
  %25 = tail call noalias dereferenceable_or_null(192) ptr @calloc(i64 noundef 8, i64 noundef 24) #12
  store ptr %25, ptr %2, align 8, !tbaa !18
  br label %28

26:                                               ; preds = %28
  %27 = mul nuw nsw i64 %24, 19
  br label %40

28:                                               ; preds = %22, %28
  %29 = phi i64 [ 0, %22 ], [ %33, %28 ]
  %30 = getelementptr inbounds [1024 x ptr], ptr %1, i64 0, i64 %29
  %31 = load ptr, ptr %30, align 8, !tbaa !5
  %32 = call fastcc ptr @strmap_upsert(ptr noundef nonnull %2, ptr noundef %31)
  store i64 1, ptr %32, align 8, !tbaa !19
  %33 = add nuw nsw i64 %29, 1
  %34 = icmp eq i64 %33, 1024
  br i1 %34, label %26, label %28, !llvm.loop !20

35:                                               ; preds = %40
  %36 = mul nuw nsw i64 %24, 7
  %37 = load i64, ptr %5, align 8, !tbaa !15
  %38 = add i64 %37, -1
  %39 = load ptr, ptr %2, align 8, !tbaa !18
  br label %73

40:                                               ; preds = %26, %40
  %41 = phi i64 [ 0, %26 ], [ %54, %40 ]
  %42 = mul nuw nsw i64 %41, 73
  %43 = add nuw nsw i64 %42, %27
  %44 = and i64 %43, 1023
  %45 = getelementptr inbounds [1024 x ptr], ptr %1, i64 0, i64 %44
  %46 = load ptr, ptr %45, align 8, !tbaa !5
  %47 = call fastcc ptr @strmap_upsert(ptr noundef nonnull %2, ptr noundef %46)
  %48 = load i64, ptr %47, align 8, !tbaa !19
  %49 = trunc i64 %41 to i16
  %50 = urem i16 %49, 7
  %51 = add nuw nsw i16 %50, 1
  %52 = zext nneg i16 %51 to i64
  %53 = add i64 %48, %52
  store i64 %53, ptr %47, align 8, !tbaa !19
  %54 = add nuw nsw i64 %41, 1
  %55 = icmp eq i64 %54, 8192
  br i1 %55, label %35, label %40, !llvm.loop !21

56:                                               ; preds = %115
  %57 = and i64 %38, -1846765514441464167
  %58 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %57, i32 2
  %59 = load i8, ptr %58, align 8, !tbaa !22
  %60 = icmp eq i8 %59, 1
  br i1 %60, label %61, label %135

61:                                               ; preds = %56, %67
  %62 = phi i64 [ %69, %67 ], [ %57, %56 ]
  %63 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %62
  %64 = load ptr, ptr %63, align 8, !tbaa !24
  %65 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %64, ptr noundef nonnull dereferenceable(18) @.str.2) #13
  %66 = icmp eq i32 %65, 0
  br i1 %66, label %138, label %67

67:                                               ; preds = %61
  %68 = add i64 %62, 1
  %69 = and i64 %68, %38
  %70 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %69, i32 2
  %71 = load i8, ptr %70, align 8, !tbaa !22
  %72 = icmp eq i8 %71, 1
  br i1 %72, label %61, label %119, !llvm.loop !25

73:                                               ; preds = %35, %115
  %74 = phi i64 [ %23, %35 ], [ %116, %115 ]
  %75 = phi i64 [ 0, %35 ], [ %117, %115 ]
  %76 = mul nuw nsw i64 %75, 131
  %77 = add nuw nsw i64 %76, %36
  %78 = and i64 %77, 1023
  %79 = getelementptr inbounds [1024 x ptr], ptr %1, i64 0, i64 %78
  %80 = load ptr, ptr %79, align 8, !tbaa !5
  %81 = load i8, ptr %80, align 1, !tbaa !26
  %82 = icmp eq i8 %81, 0
  br i1 %82, label %93, label %83

83:                                               ; preds = %73, %83
  %84 = phi i8 [ %91, %83 ], [ %81, %73 ]
  %85 = phi ptr [ %90, %83 ], [ %80, %73 ]
  %86 = phi i64 [ %89, %83 ], [ -3750763034362895579, %73 ]
  %87 = zext i8 %84 to i64
  %88 = xor i64 %86, %87
  %89 = mul i64 %88, 1099511628211
  %90 = getelementptr inbounds i8, ptr %85, i64 1
  %91 = load i8, ptr %90, align 1, !tbaa !26
  %92 = icmp eq i8 %91, 0
  br i1 %92, label %93, label %83, !llvm.loop !27

93:                                               ; preds = %83, %73
  %94 = phi i64 [ -3750763034362895579, %73 ], [ %89, %83 ]
  %95 = and i64 %94, %38
  %96 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %95, i32 2
  %97 = load i8, ptr %96, align 8, !tbaa !22
  %98 = icmp eq i8 %97, 1
  br i1 %98, label %99, label %115

99:                                               ; preds = %93, %105
  %100 = phi i64 [ %107, %105 ], [ %95, %93 ]
  %101 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %100
  %102 = load ptr, ptr %101, align 8, !tbaa !24
  %103 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %102, ptr noundef nonnull dereferenceable(1) %80) #13
  %104 = icmp eq i32 %103, 0
  br i1 %104, label %111, label %105

105:                                              ; preds = %99
  %106 = add i64 %100, 1
  %107 = and i64 %106, %38
  %108 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %107, i32 2
  %109 = load i8, ptr %108, align 8, !tbaa !22
  %110 = icmp eq i8 %109, 1
  br i1 %110, label %99, label %115, !llvm.loop !25

111:                                              ; preds = %99
  %112 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %100, i32 1
  %113 = load i64, ptr %112, align 8, !tbaa !19
  %114 = add nsw i64 %113, %74
  br label %115

115:                                              ; preds = %105, %93, %111
  %116 = phi i64 [ %114, %111 ], [ %74, %93 ], [ %74, %105 ]
  %117 = add nuw nsw i64 %75, 1
  %118 = icmp eq i64 %117, 2048
  br i1 %118, label %56, label %73, !llvm.loop !28

119:                                              ; preds = %67
  br i1 %60, label %120, label %135

120:                                              ; preds = %119, %126
  %121 = phi i64 [ %128, %126 ], [ %57, %119 ]
  %122 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %121
  %123 = load ptr, ptr %122, align 8, !tbaa !24
  %124 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %123, ptr noundef nonnull dereferenceable(18) @.str.2) #13
  %125 = icmp eq i32 %124, 0
  br i1 %125, label %132, label %126

126:                                              ; preds = %120
  %127 = add i64 %121, 1
  %128 = and i64 %127, %38
  %129 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %128, i32 2
  %130 = load i8, ptr %129, align 8, !tbaa !22
  %131 = icmp eq i8 %130, 1
  br i1 %131, label %120, label %135, !llvm.loop !25

132:                                              ; preds = %120
  %133 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %121, i32 1
  %134 = load i64, ptr %133, align 8, !tbaa !19
  br label %135

135:                                              ; preds = %126, %56, %119, %132
  %136 = phi i64 [ %134, %132 ], [ 3, %119 ], [ 3, %56 ], [ 3, %126 ]
  %137 = add nsw i64 %136, %116
  br label %138

138:                                              ; preds = %61, %135
  %139 = phi i64 [ %137, %135 ], [ %116, %61 ]
  %140 = icmp eq i64 %37, 0
  br i1 %140, label %157, label %141

141:                                              ; preds = %138
  %142 = and i64 %37, 1
  %143 = icmp eq i64 %37, 1
  br i1 %143, label %187, label %144

144:                                              ; preds = %141
  %145 = and i64 %37, -2
  br label %161

146:                                              ; preds = %200, %154
  %147 = phi i64 [ %155, %154 ], [ 0, %200 ]
  %148 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %147, i32 2
  %149 = load i8, ptr %148, align 8, !tbaa !22
  %150 = icmp eq i8 %149, 1
  br i1 %150, label %151, label %154

151:                                              ; preds = %146
  %152 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %147
  %153 = load ptr, ptr %152, align 8, !tbaa !24
  tail call void @free(ptr noundef %153) #10
  br label %154

154:                                              ; preds = %151, %146
  %155 = add nuw i64 %147, 1
  %156 = icmp eq i64 %155, %37
  br i1 %156, label %157, label %146, !llvm.loop !29

157:                                              ; preds = %154, %138
  %158 = phi i64 [ %139, %138 ], [ %201, %154 ]
  tail call void @free(ptr noundef nonnull %39) #10
  call void @llvm.lifetime.end.p0(i64 24, ptr nonnull %2) #10
  %159 = add nuw nsw i64 %24, 1
  %160 = icmp eq i64 %159, 120
  br i1 %160, label %18, label %22, !llvm.loop !30

161:                                              ; preds = %182, %144
  %162 = phi i64 [ %139, %144 ], [ %183, %182 ]
  %163 = phi i64 [ 0, %144 ], [ %184, %182 ]
  %164 = phi i64 [ 0, %144 ], [ %185, %182 ]
  %165 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %163, i32 2
  %166 = load i8, ptr %165, align 8, !tbaa !22
  %167 = icmp eq i8 %166, 1
  br i1 %167, label %168, label %172

168:                                              ; preds = %161
  %169 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %163, i32 1
  %170 = load i64, ptr %169, align 8, !tbaa !31
  %171 = add nsw i64 %170, %162
  br label %172

172:                                              ; preds = %161, %168
  %173 = phi i64 [ %171, %168 ], [ %162, %161 ]
  %174 = or disjoint i64 %163, 1
  %175 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %174, i32 2
  %176 = load i8, ptr %175, align 8, !tbaa !22
  %177 = icmp eq i8 %176, 1
  br i1 %177, label %178, label %182

178:                                              ; preds = %172
  %179 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %174, i32 1
  %180 = load i64, ptr %179, align 8, !tbaa !31
  %181 = add nsw i64 %180, %173
  br label %182

182:                                              ; preds = %178, %172
  %183 = phi i64 [ %181, %178 ], [ %173, %172 ]
  %184 = add nuw i64 %163, 2
  %185 = add i64 %164, 2
  %186 = icmp eq i64 %185, %145
  br i1 %186, label %187, label %161, !llvm.loop !32

187:                                              ; preds = %182, %141
  %188 = phi i64 [ undef, %141 ], [ %183, %182 ]
  %189 = phi i64 [ %139, %141 ], [ %183, %182 ]
  %190 = phi i64 [ 0, %141 ], [ %184, %182 ]
  %191 = icmp eq i64 %142, 0
  br i1 %191, label %200, label %192

192:                                              ; preds = %187
  %193 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %190, i32 2
  %194 = load i8, ptr %193, align 8, !tbaa !22
  %195 = icmp eq i8 %194, 1
  br i1 %195, label %196, label %200

196:                                              ; preds = %192
  %197 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %190, i32 1
  %198 = load i64, ptr %197, align 8, !tbaa !31
  %199 = add nsw i64 %198, %189
  br label %200

200:                                              ; preds = %192, %196, %187
  %201 = phi i64 [ %188, %187 ], [ %199, %196 ], [ %189, %192 ]
  br label %146

202:                                              ; preds = %208
  %203 = load i64, ptr %19, align 8, !tbaa !11
  %204 = add i64 %203, -1
  %205 = load ptr, ptr %3, align 8, !tbaa !14
  %206 = load i64, ptr %20, align 8, !tbaa !33
  %207 = add i64 %206, -8192
  br label %220

208:                                              ; preds = %18, %208
  %209 = phi i64 [ 0, %18 ], [ %217, %208 ]
  %210 = mul nuw nsw i64 %209, 17
  %211 = add nuw nsw i64 %210, 3
  %212 = trunc i64 %209 to i32
  %213 = mul nuw nsw i32 %212, 31
  %214 = add nuw nsw i32 %213, 7
  %215 = urem i32 %214, 100000
  %216 = zext nneg i32 %215 to i64
  call fastcc void @intmap_put(ptr noundef nonnull %3, i64 noundef %211, i64 noundef %216)
  %217 = add nuw nsw i64 %209, 1
  %218 = icmp eq i64 %217, 32768
  br i1 %218, label %202, label %208, !llvm.loop !34

219:                                              ; preds = %240
  store i64 %207, ptr %20, align 8, !tbaa !33
  br label %252

220:                                              ; preds = %202, %240
  %221 = phi i64 [ 0, %202 ], [ %244, %240 ]
  %222 = phi i64 [ 0, %202 ], [ %243, %240 ]
  %223 = mul nuw nsw i64 %221, 17
  %224 = or disjoint i64 %223, 3
  %225 = mul i64 %224, -49064778989728563
  %226 = lshr i64 %225, 33
  %227 = xor i64 %226, %225
  br label %228

228:                                              ; preds = %237, %220
  %229 = phi i64 [ %227, %220 ], [ %238, %237 ]
  %230 = and i64 %229, %204
  %231 = getelementptr inbounds %struct.IntEntry, ptr %205, i64 %230, i32 2
  %232 = load i8, ptr %231, align 8, !tbaa !35
  switch i8 %232, label %237 [
    i8 0, label %239
    i8 1, label %233
  ]

233:                                              ; preds = %228
  %234 = getelementptr inbounds %struct.IntEntry, ptr %205, i64 %230
  %235 = load i64, ptr %234, align 8, !tbaa !37
  %236 = icmp eq i64 %235, %224
  br i1 %236, label %240, label %237

237:                                              ; preds = %233, %228
  %238 = add i64 %230, 1
  br label %228, !llvm.loop !38

239:                                              ; preds = %228
  tail call void @abort() #14
  unreachable

240:                                              ; preds = %233
  %241 = getelementptr inbounds %struct.IntEntry, ptr %205, i64 %230, i32 1
  %242 = load i64, ptr %241, align 8, !tbaa !39
  store i8 2, ptr %231, align 8, !tbaa !35
  %243 = add nsw i64 %242, %222
  %244 = add nuw nsw i64 %221, 4
  %245 = icmp ult i64 %221, 32764
  br i1 %245, label %220, label %219, !llvm.loop !40

246:                                              ; preds = %252
  %247 = load i64, ptr %20, align 8, !tbaa !33
  %248 = add nsw i64 %247, %243
  %249 = load i64, ptr %19, align 8, !tbaa !11
  %250 = icmp eq i64 %249, 0
  %251 = load ptr, ptr %3, align 8
  br label %260

252:                                              ; preds = %219, %252
  %253 = phi i64 [ 0, %219 ], [ %258, %252 ]
  %254 = mul nuw nsw i64 %253, 13
  %255 = add nuw nsw i64 %254, 1000000
  %256 = mul nuw nsw i64 %253, 5
  %257 = add nuw nsw i64 %256, 1
  call fastcc void @intmap_put(ptr noundef nonnull %3, i64 noundef %255, i64 noundef %257)
  %258 = add nuw nsw i64 %253, 1
  %259 = icmp eq i64 %258, 8192
  br i1 %259, label %246, label %252, !llvm.loop !41

260:                                              ; preds = %246, %264
  %261 = phi i32 [ 0, %246 ], [ %266, %264 ]
  %262 = phi i64 [ %248, %246 ], [ %265, %264 ]
  br i1 %250, label %264, label %268

263:                                              ; preds = %264
  tail call void @free(ptr noundef %251) #10
  br label %288

264:                                              ; preds = %282, %260
  %265 = phi i64 [ %262, %260 ], [ %283, %282 ]
  %266 = add nuw nsw i32 %261, 1
  %267 = icmp eq i32 %266, 40
  br i1 %267, label %263, label %260, !llvm.loop !42

268:                                              ; preds = %260, %282
  %269 = phi i64 [ %284, %282 ], [ 0, %260 ]
  %270 = phi i64 [ %283, %282 ], [ %262, %260 ]
  %271 = getelementptr inbounds %struct.IntEntry, ptr %251, i64 %269, i32 2
  %272 = load i8, ptr %271, align 8, !tbaa !35
  %273 = icmp eq i8 %272, 1
  br i1 %273, label %274, label %282

274:                                              ; preds = %268
  %275 = getelementptr inbounds %struct.IntEntry, ptr %251, i64 %269
  %276 = load i64, ptr %275, align 8, !tbaa !37
  %277 = srem i64 %276, 997
  %278 = getelementptr inbounds %struct.IntEntry, ptr %251, i64 %269, i32 1
  %279 = load i64, ptr %278, align 8, !tbaa !39
  %280 = mul nsw i64 %277, %279
  %281 = add nsw i64 %280, %270
  br label %282

282:                                              ; preds = %268, %274
  %283 = phi i64 [ %281, %274 ], [ %270, %268 ]
  %284 = add nuw i64 %269, 1
  %285 = icmp eq i64 %284, %249
  br i1 %285, label %264, label %268, !llvm.loop !43

286:                                              ; preds = %288
  %287 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str.3, i64 noundef %158, i64 noundef %265)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %3) #10
  call void @llvm.lifetime.end.p0(i64 8192, ptr nonnull %1) #10
  ret i32 0

288:                                              ; preds = %263, %288
  %289 = phi i64 [ 0, %263 ], [ %292, %288 ]
  %290 = getelementptr inbounds [1024 x ptr], ptr %1, i64 0, i64 %289
  %291 = load ptr, ptr %290, align 8, !tbaa !5
  tail call void @free(ptr noundef %291) #10
  %292 = add nuw nsw i64 %289, 1
  %293 = icmp eq i64 %292, 1024
  br i1 %293, label %286, label %288, !llvm.loop !44
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #2

; Function Attrs: nofree nounwind
declare noundef i32 @sprintf(ptr noalias nocapture noundef writeonly, ptr nocapture noundef readonly, ...) local_unnamed_addr #3

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: nounwind uwtable
define internal fastcc nonnull ptr @strmap_upsert(ptr nocapture noundef %0, ptr nocapture noundef readonly %1) unnamed_addr #0 {
  %3 = getelementptr inbounds %struct.StrMap, ptr %0, i64 0, i32 2
  %4 = load i64, ptr %3, align 8, !tbaa !17
  %5 = mul i64 %4, 10
  %6 = add i64 %5, 10
  %7 = getelementptr inbounds %struct.StrMap, ptr %0, i64 0, i32 1
  %8 = load i64, ptr %7, align 8, !tbaa !15
  %9 = mul i64 %8, 7
  %10 = icmp ult i64 %6, %9
  br i1 %10, label %54, label %11

11:                                               ; preds = %2
  %12 = shl i64 %8, 1
  %13 = load ptr, ptr %0, align 8, !tbaa !18
  %14 = tail call noalias ptr @calloc(i64 noundef %12, i64 noundef 24) #12
  store ptr %14, ptr %0, align 8, !tbaa !18
  store i64 %12, ptr %7, align 8, !tbaa !15
  %15 = add i64 %12, -1
  %16 = icmp eq i64 %8, 0
  br i1 %16, label %52, label %17

17:                                               ; preds = %11, %49
  %18 = phi i64 [ %50, %49 ], [ 0, %11 ]
  %19 = getelementptr inbounds %struct.StrEntry, ptr %13, i64 %18
  %20 = getelementptr inbounds %struct.StrEntry, ptr %13, i64 %18, i32 2
  %21 = load i8, ptr %20, align 8, !tbaa !22
  %22 = icmp eq i8 %21, 1
  br i1 %22, label %23, label %49

23:                                               ; preds = %17
  %24 = load ptr, ptr %19, align 8, !tbaa !24
  %25 = load i8, ptr %24, align 1, !tbaa !26
  %26 = icmp eq i8 %25, 0
  br i1 %26, label %37, label %27

27:                                               ; preds = %23, %27
  %28 = phi i8 [ %35, %27 ], [ %25, %23 ]
  %29 = phi ptr [ %34, %27 ], [ %24, %23 ]
  %30 = phi i64 [ %33, %27 ], [ -3750763034362895579, %23 ]
  %31 = zext i8 %28 to i64
  %32 = xor i64 %30, %31
  %33 = mul i64 %32, 1099511628211
  %34 = getelementptr inbounds i8, ptr %29, i64 1
  %35 = load i8, ptr %34, align 1, !tbaa !26
  %36 = icmp eq i8 %35, 0
  br i1 %36, label %37, label %27, !llvm.loop !27

37:                                               ; preds = %27, %23
  %38 = phi i64 [ -3750763034362895579, %23 ], [ %33, %27 ]
  %39 = load ptr, ptr %0, align 8, !tbaa !18
  br label %40

40:                                               ; preds = %40, %37
  %41 = phi i64 [ %38, %37 ], [ %46, %40 ]
  %42 = and i64 %41, %15
  %43 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %42, i32 2
  %44 = load i8, ptr %43, align 8, !tbaa !22
  %45 = icmp eq i8 %44, 1
  %46 = add i64 %42, 1
  br i1 %45, label %40, label %47, !llvm.loop !45

47:                                               ; preds = %40
  %48 = getelementptr inbounds %struct.StrEntry, ptr %39, i64 %42
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 8 dereferenceable(24) %48, ptr noundef nonnull align 8 dereferenceable(24) %19, i64 24, i1 false), !tbaa.struct !46
  br label %49

49:                                               ; preds = %47, %17
  %50 = add nuw i64 %18, 1
  %51 = icmp eq i64 %50, %8
  br i1 %51, label %52, label %17, !llvm.loop !47

52:                                               ; preds = %49, %11
  tail call void @free(ptr noundef %13) #10
  %53 = load i64, ptr %7, align 8, !tbaa !15
  br label %54

54:                                               ; preds = %52, %2
  %55 = phi i64 [ %53, %52 ], [ %8, %2 ]
  %56 = add i64 %55, -1
  %57 = load i8, ptr %1, align 1, !tbaa !26
  %58 = icmp eq i8 %57, 0
  br i1 %58, label %69, label %59

59:                                               ; preds = %54, %59
  %60 = phi i8 [ %67, %59 ], [ %57, %54 ]
  %61 = phi ptr [ %66, %59 ], [ %1, %54 ]
  %62 = phi i64 [ %65, %59 ], [ -3750763034362895579, %54 ]
  %63 = zext i8 %60 to i64
  %64 = xor i64 %62, %63
  %65 = mul i64 %64, 1099511628211
  %66 = getelementptr inbounds i8, ptr %61, i64 1
  %67 = load i8, ptr %66, align 1, !tbaa !26
  %68 = icmp eq i8 %67, 0
  br i1 %68, label %69, label %59, !llvm.loop !27

69:                                               ; preds = %59, %54
  %70 = phi i64 [ -3750763034362895579, %54 ], [ %65, %59 ]
  %71 = load ptr, ptr %0, align 8, !tbaa !18
  %72 = and i64 %70, %56
  %73 = getelementptr inbounds %struct.StrEntry, ptr %71, i64 %72, i32 2
  %74 = load i8, ptr %73, align 8, !tbaa !22
  %75 = icmp eq i8 %74, 1
  br i1 %75, label %76, label %88

76:                                               ; preds = %69, %82
  %77 = phi i64 [ %84, %82 ], [ %72, %69 ]
  %78 = getelementptr inbounds %struct.StrEntry, ptr %71, i64 %77
  %79 = load ptr, ptr %78, align 8, !tbaa !24
  %80 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %79, ptr noundef nonnull dereferenceable(1) %1) #13
  %81 = icmp eq i32 %80, 0
  br i1 %81, label %98, label %82

82:                                               ; preds = %76
  %83 = add i64 %77, 1
  %84 = and i64 %83, %56
  %85 = getelementptr inbounds %struct.StrEntry, ptr %71, i64 %84, i32 2
  %86 = load i8, ptr %85, align 8, !tbaa !22
  %87 = icmp eq i8 %86, 1
  br i1 %87, label %76, label %88, !llvm.loop !48

88:                                               ; preds = %82, %69
  %89 = phi i64 [ %72, %69 ], [ %84, %82 ]
  %90 = phi ptr [ %73, %69 ], [ %85, %82 ]
  %91 = tail call i64 @strlen(ptr noundef nonnull dereferenceable(1) %1) #13
  %92 = add i64 %91, 1
  %93 = tail call noalias ptr @malloc(i64 noundef %92) #11
  tail call void @llvm.memcpy.p0.p0.i64(ptr align 1 %93, ptr nonnull align 1 %1, i64 %92, i1 false)
  %94 = getelementptr inbounds %struct.StrEntry, ptr %71, i64 %89
  store ptr %93, ptr %94, align 8, !tbaa !24
  %95 = getelementptr inbounds %struct.StrEntry, ptr %71, i64 %89, i32 1
  store i64 0, ptr %95, align 8, !tbaa !31
  store i8 1, ptr %90, align 8, !tbaa !22
  %96 = load i64, ptr %3, align 8, !tbaa !17
  %97 = add i64 %96, 1
  store i64 %97, ptr %3, align 8, !tbaa !17
  br label %98

98:                                               ; preds = %76, %88
  %99 = phi i64 [ %89, %88 ], [ %77, %76 ]
  %100 = getelementptr inbounds %struct.StrEntry, ptr %71, i64 %99, i32 1
  ret ptr %100
}

; Function Attrs: nounwind uwtable
define internal fastcc void @intmap_put(ptr nocapture noundef %0, i64 noundef %1, i64 noundef %2) unnamed_addr #0 {
  %4 = getelementptr inbounds %struct.IntMap, ptr %0, i64 0, i32 3
  %5 = load i64, ptr %4, align 8, !tbaa !49
  %6 = mul i64 %5, 10
  %7 = add i64 %6, 10
  %8 = getelementptr inbounds %struct.IntMap, ptr %0, i64 0, i32 1
  %9 = load i64, ptr %8, align 8, !tbaa !11
  %10 = mul i64 %9, 7
  %11 = icmp ult i64 %7, %10
  br i1 %11, label %51, label %12

12:                                               ; preds = %3
  %13 = getelementptr inbounds %struct.IntMap, ptr %0, i64 0, i32 2
  %14 = load i64, ptr %13, align 8, !tbaa !33
  %15 = shl i64 %14, 1
  %16 = icmp uge i64 %15, %9
  %17 = zext i1 %16 to i64
  %18 = shl i64 %9, %17
  %19 = load ptr, ptr %0, align 8, !tbaa !14
  %20 = tail call noalias ptr @calloc(i64 noundef %18, i64 noundef 24) #12
  store ptr %20, ptr %0, align 8, !tbaa !14
  store i64 %18, ptr %8, align 8, !tbaa !11
  store i64 %14, ptr %4, align 8, !tbaa !49
  %21 = add i64 %18, -1
  %22 = icmp eq i64 %9, 0
  br i1 %22, label %49, label %23

23:                                               ; preds = %12, %46
  %24 = phi i64 [ %47, %46 ], [ 0, %12 ]
  %25 = getelementptr inbounds %struct.IntEntry, ptr %19, i64 %24
  %26 = getelementptr inbounds %struct.IntEntry, ptr %19, i64 %24, i32 2
  %27 = load i8, ptr %26, align 8, !tbaa !35
  %28 = icmp eq i8 %27, 1
  br i1 %28, label %29, label %46

29:                                               ; preds = %23
  %30 = load i64, ptr %25, align 8, !tbaa !37
  %31 = lshr i64 %30, 33
  %32 = xor i64 %31, %30
  %33 = mul i64 %32, -49064778989728563
  %34 = lshr i64 %33, 33
  %35 = xor i64 %34, %33
  %36 = load ptr, ptr %0, align 8, !tbaa !14
  br label %37

37:                                               ; preds = %37, %29
  %38 = phi i64 [ %35, %29 ], [ %43, %37 ]
  %39 = and i64 %38, %21
  %40 = getelementptr inbounds %struct.IntEntry, ptr %36, i64 %39, i32 2
  %41 = load i8, ptr %40, align 8, !tbaa !35
  %42 = icmp eq i8 %41, 1
  %43 = add i64 %39, 1
  br i1 %42, label %37, label %44, !llvm.loop !50

44:                                               ; preds = %37
  %45 = getelementptr inbounds %struct.IntEntry, ptr %36, i64 %39
  tail call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 8 dereferenceable(24) %45, ptr noundef nonnull align 8 dereferenceable(24) %25, i64 24, i1 false), !tbaa.struct !51
  br label %46

46:                                               ; preds = %44, %23
  %47 = add nuw i64 %24, 1
  %48 = icmp eq i64 %47, %9
  br i1 %48, label %49, label %23, !llvm.loop !52

49:                                               ; preds = %46, %12
  tail call void @free(ptr noundef %19) #10
  %50 = load i64, ptr %8, align 8, !tbaa !11
  br label %51

51:                                               ; preds = %49, %3
  %52 = phi i64 [ %50, %49 ], [ %9, %3 ]
  %53 = add i64 %52, -1
  %54 = lshr i64 %1, 33
  %55 = xor i64 %54, %1
  %56 = mul i64 %55, -49064778989728563
  %57 = lshr i64 %56, 33
  %58 = xor i64 %57, %56
  %59 = load ptr, ptr %0, align 8, !tbaa !14
  br label %60

60:                                               ; preds = %72, %51
  %61 = phi i64 [ -1, %51 ], [ %76, %72 ]
  %62 = phi i64 [ %58, %51 ], [ %77, %72 ]
  %63 = and i64 %62, %53
  %64 = getelementptr inbounds %struct.IntEntry, ptr %59, i64 %63, i32 2
  %65 = load i8, ptr %64, align 8, !tbaa !35
  switch i8 %65, label %72 [
    i8 0, label %78
    i8 1, label %66
  ]

66:                                               ; preds = %60
  %67 = getelementptr inbounds %struct.IntEntry, ptr %59, i64 %63
  %68 = load i64, ptr %67, align 8, !tbaa !37
  %69 = icmp eq i64 %68, %1
  br i1 %69, label %70, label %72

70:                                               ; preds = %66
  %71 = getelementptr inbounds %struct.IntEntry, ptr %59, i64 %63, i32 1
  store i64 %2, ptr %71, align 8, !tbaa !39
  br label %91

72:                                               ; preds = %60, %66
  %73 = icmp eq i8 %65, 2
  %74 = icmp slt i64 %61, 0
  %75 = select i1 %73, i1 %74, i1 false
  %76 = select i1 %75, i64 %63, i64 %61
  %77 = add i64 %63, 1
  br label %60, !llvm.loop !53

78:                                               ; preds = %60
  %79 = icmp slt i64 %61, 0
  %80 = select i1 %79, i64 %63, i64 %61
  br i1 %79, label %81, label %84

81:                                               ; preds = %78
  %82 = load i64, ptr %4, align 8, !tbaa !49
  %83 = add i64 %82, 1
  store i64 %83, ptr %4, align 8, !tbaa !49
  br label %84

84:                                               ; preds = %81, %78
  %85 = getelementptr inbounds %struct.IntEntry, ptr %59, i64 %80
  store i64 %1, ptr %85, align 8, !tbaa !37
  %86 = getelementptr inbounds %struct.IntEntry, ptr %59, i64 %80, i32 1
  store i64 %2, ptr %86, align 8, !tbaa !39
  %87 = getelementptr inbounds %struct.IntEntry, ptr %59, i64 %80, i32 2
  store i8 1, ptr %87, align 8, !tbaa !35
  %88 = getelementptr inbounds %struct.IntMap, ptr %0, i64 0, i32 2
  %89 = load i64, ptr %88, align 8, !tbaa !33
  %90 = add i64 %89, 1
  store i64 %90, ptr %88, align 8, !tbaa !33
  br label %91

91:                                               ; preds = %84, %70
  ret void
}

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #4

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #3

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @calloc(i64 noundef, i64 noundef) local_unnamed_addr #5

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare i32 @strcmp(ptr nocapture noundef, ptr nocapture noundef) local_unnamed_addr #6

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare i64 @strlen(ptr nocapture noundef) local_unnamed_addr #6

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #7

; Function Attrs: noreturn nounwind
declare void @abort() local_unnamed_addr #8

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #9

attributes #0 = { nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #3 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #4 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #5 = { mustprogress nofree nounwind willreturn allockind("alloc,zeroed") allocsize(0,1) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #6 = { mustprogress nofree nounwind willreturn memory(argmem: read) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #7 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #8 = { noreturn nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #9 = { nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #10 = { nounwind }
attributes #11 = { nounwind allocsize(0) }
attributes #12 = { nounwind allocsize(0,1) }
attributes #13 = { nounwind willreturn memory(read) }
attributes #14 = { noreturn nounwind }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"Ubuntu clang version 18.1.3 (1ubuntu1)"}
!5 = !{!6, !6, i64 0}
!6 = !{!"any pointer", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = distinct !{!9, !10}
!10 = !{!"llvm.loop.mustprogress"}
!11 = !{!12, !13, i64 8}
!12 = !{!"", !6, i64 0, !13, i64 8, !13, i64 16, !13, i64 24}
!13 = !{!"long", !7, i64 0}
!14 = !{!12, !6, i64 0}
!15 = !{!16, !13, i64 8}
!16 = !{!"", !6, i64 0, !13, i64 8, !13, i64 16}
!17 = !{!16, !13, i64 16}
!18 = !{!16, !6, i64 0}
!19 = !{!13, !13, i64 0}
!20 = distinct !{!20, !10}
!21 = distinct !{!21, !10}
!22 = !{!23, !7, i64 16}
!23 = !{!"", !6, i64 0, !13, i64 8, !7, i64 16}
!24 = !{!23, !6, i64 0}
!25 = distinct !{!25, !10}
!26 = !{!7, !7, i64 0}
!27 = distinct !{!27, !10}
!28 = distinct !{!28, !10}
!29 = distinct !{!29, !10}
!30 = distinct !{!30, !10}
!31 = !{!23, !13, i64 8}
!32 = distinct !{!32, !10}
!33 = !{!12, !13, i64 16}
!34 = distinct !{!34, !10}
!35 = !{!36, !7, i64 16}
!36 = !{!"", !13, i64 0, !13, i64 8, !7, i64 16}
!37 = !{!36, !13, i64 0}
!38 = distinct !{!38, !10}
!39 = !{!36, !13, i64 8}
!40 = distinct !{!40, !10}
!41 = distinct !{!41, !10}
!42 = distinct !{!42, !10}
!43 = distinct !{!43, !10}
!44 = distinct !{!44, !10}
!45 = distinct !{!45, !10}
!46 = !{i64 0, i64 8, !5, i64 8, i64 8, !19, i64 16, i64 1, !26}
!47 = distinct !{!47, !10}
!48 = distinct !{!48, !10}
!49 = !{!12, !13, i64 24}
!50 = distinct !{!50, !10}
!51 = !{i64 0, i64 8, !19, i64 8, i64 8, !19, i64 16, i64 1, !26}
!52 = distinct !{!52, !10}
!53 = distinct !{!53, !10}
