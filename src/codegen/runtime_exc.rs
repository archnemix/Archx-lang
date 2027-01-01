//! AX-047: compat-dialect exception runtime IR.
//!
//! Exceptions propagate through a single shared pending-exception pointer (linkonce_odr so
//! separately compiled modules observe the same slot) plus an active-exception slot for bare
//! `raise`. There is no LLVM unwinding, personality, or setjmp: callers check the slot after
//! fallible operations and route through ordinary CFG cleanup. Exception objects are
//! reference-counted process-heap structs (`%ArchxExc`), never region-allocated, so a region rewind
//! during unwinding cannot free an in-flight exception. Traceback frames are static file/function
//! names plus line numbers prepended as the exception propagates outward; the uncaught printer
//! writes CPython-shaped output to stderr and exits 1.
use std::fmt::Write as _;

use super::*;

impl Codegen {
    pub(super) fn emit_exception_runtime(&self, out: &mut String) {
        if !self.used_exception_rt
            && self.dialect != crate::dialect::Dialect::Compat
        {
            return;
        }
        // Shared state is needed even in a compat module that only calls a raising function.
        // AX-047/LNK1227: each separately compiled module used to carry its own copy of these
        // slots. `linkonce_odr` emits a COMDAT `.default.<obj>` member per object and the MSVC
        // linker (clang -Wl on Windows) rejects the conflicting weak extern definitions with
        // LNK1227; plain `weak` globals are not enough either (LLVM 20 COFF still emits them as
        // COMDAT with a `.weak.__archx_exc_pending.default.<obj>` member). The robust shape is
        // a single strong definition: only the root of the module graph defines the slots
        // (plain `global`), and every other module carries a plain `external` declaration that
        // resolves to the root's definition at link time. The text is valid LLVM IR for clang
        // on every target, and the root object is always linked, so exactly one definition
        // reaches the linker — every module observes the same slot (the intended semantics).
        if self.is_root {
            out.push_str(
                "@__archx_exc_pending = global ptr null, align 8\n\
                 @__archx_exc_active = global ptr null, align 8\n\n",
            );
        } else {
            out.push_str(
                "@__archx_exc_pending = external global ptr\n\
                 @__archx_exc_active = external global ptr\n\n",
            );
        }
        if !self.used_exception_rt {
            return;
        }

        // Libc declarations used only by the exception runtime. Avoid duplicating a declaration
        // another runtime block in this same module already emits.
        out.push_str("declare i32 @fputs(ptr nocapture readonly, ptr) nounwind\n");
        out.push_str("declare i32 @fprintf(ptr nocapture, ptr nocapture readonly, ...) nounwind\n");
        if self.module != "std.io" && self.module != "std.fs" && !self.used_file_print {
            out.push_str("declare i64 @fwrite(ptr nocapture, i64, i64, ptr) nounwind\n");
        }
        if self.target.is_windows() {
            if self.module != "std.io" {
                out.push_str("declare ptr @__acrt_iob_func(i32) nounwind\n");
            }
        } else if self.module != "std.io" {
            let global = self.std_stream_global("stderr");
            out.push_str(&format!("@{global} = external global ptr\n"));
        }
        out.push('\n');

        // ---- class names and ancestor masks ------------------------------------------------
        for (i, c) in crate::exceptions::CLASSES.iter().enumerate() {
            emit_cstr_global(out, &format!("@.exc.name.{i}"), c.name);
        }
        emit_cstr_global(out, "@.exc.hdr", "Traceback (most recent call last):\n");
        emit_cstr_global(out, "@.exc.fileprefix", "  File \"");
        emit_cstr_global(out, "@.exc.lineprefix", "\", line ");
        emit_cstr_global(out, "@.exc.infunc", ", in ");
        emit_cstr_global(out, "@.exc.colon", ": ");
        emit_cstr_global(out, "@.exc.nl", "\n");
        emit_cstr_global(out, "@.exc.fmt.ll", "%lld");
        emit_cstr_global(out, "@.exc.msg.intparse", "invalid literal for int() with base 10");
        emit_cstr_global(out, "@.exc.msg.floatparse", "could not convert string to float");
        emit_cstr_global(out, "@.exc.msg.ordchar", "ord() expected a character");
        emit_cstr_global(out, "@.exc.msg.chrrange", "chr() arg not in range(0x110000)");
        emit_cstr_global(out, "@.exc.msg.strindex", "string index out of range");
        emit_cstr_global(out, "@.exc.msg.slicestep", "slice step cannot be zero");
        emit_cstr_global(out, "@.exc.msg.emptysep", "empty separator");
        emit_cstr_global(out, "@.exc.msg.intprefix", "invalid literal for int() with base 10: ");
        emit_cstr_global(out, "@.exc.msg.floatprefix", "could not convert string to float: ");

        let mut helpers = String::new();
        helpers.push('\n');
        helpers.push_str(
            "define private fastcc i64 @archx_exc_ancestor_mask(i64 %kind) nounwind readnone {\nentry:\n  switch i64 %kind, label %default [\n",
        );
        for i in 0..crate::exceptions::CLASSES.len() {
            let _ = writeln!(helpers, "    i64 {i}, label %k{i}");
        }
        helpers.push_str("  ]\n");
        for i in 0..crate::exceptions::CLASSES.len() {
            let _ = writeln!(
                helpers,
                "k{i}:\n  ret i64 {}\n",
                crate::exceptions::ancestor_mask(i as u16)
            );
        }
        let _ = writeln!(
            helpers,
            "default:\n  ret i64 {}\n}}\n",
            1u64 << crate::exceptions::EXCEPTION
        );

        helpers.push_str(
            "define private fastcc ptr @archx_exc_class_name(i64 %kind) nounwind readnone {\nentry:\n  switch i64 %kind, label %default [\n",
        );
        for i in 0..crate::exceptions::CLASSES.len() {
            let _ = writeln!(helpers, "    i64 {i}, label %k{i}");
        }
        helpers.push_str("  ]\n");
        for i in 0..crate::exceptions::CLASSES.len() {
            let _ = writeln!(
                helpers,
                "k{i}:\n  ret ptr @.exc.name.{i}\n"
            );
        }
        let _ = writeln!(
            helpers,
            "default:\n  ret ptr @.exc.name.{}\n}}\n",
            crate::exceptions::EXCEPTION
        );

        // ---- construction / refcount / traceback frames ------------------------------------
        let parse_helper = r#"define private fastcc void @archx_exc_raise_parse(%ArchxStr %s, ptr %prefix, i64 %plen) nounwind {
entry:
  %pre = call fastcc %ArchxStr @archx_str_from_slice(ptr %prefix, i64 %plen, ptr null)
  %t1 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %pre, %ArchxStr { i64 167503724545, i64 0 }, ptr null)
  %t2 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t1, %ArchxStr %s, ptr null)
  %t3 = call fastcc %ArchxStr @archx_str_concat(%ArchxStr %t2, %ArchxStr { i64 167503724545, i64 0 }, ptr null)
  %e = call fastcc ptr @archx_exc_new(i64 9, %ArchxStr %t3)
  call fastcc void @archx_str_drop(%ArchxStr %pre)
  call fastcc void @archx_str_drop(%ArchxStr %t1)
  call fastcc void @archx_str_drop(%ArchxStr %t2)
  call fastcc void @archx_str_drop(%ArchxStr %t3)
  store ptr %e, ptr @__archx_exc_pending, align 8
  ret void
}

"#.to_string();
        helpers.push_str(&parse_helper);
        helpers.push_str(
            r#"define private fastcc void @archx_exc_raise_cstr(i64 %kind, ptr %msg, i64 %len) nounwind {
entry:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %msg, i64 %len, ptr null)
  %e = call fastcc ptr @archx_exc_new(i64 %kind, %ArchxStr %s)
  call fastcc void @archx_str_drop(%ArchxStr %s)
  store ptr %e, ptr @__archx_exc_pending, align 8
  ret void
}

define private fastcc ptr @archx_exc_new(i64 %kind, %ArchxStr %msg) nounwind {
entry:
  %m = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %msg)
  %raw = call noalias align 8 ptr @malloc(i64 40)
  %isnull = icmp eq ptr %raw, null
  br i1 %isnull, label %oom, label %init
oom:
  call void @archx_oom_fail()
  unreachable
init:
  store i64 %kind, ptr %raw, align 8
  %refsp = getelementptr inbounds %ArchxExc, ptr %raw, i32 0, i32 1
  store i64 1, ptr %refsp, align 8
  %msgp = getelementptr inbounds %ArchxExc, ptr %raw, i32 0, i32 2
  store %ArchxStr %m, ptr %msgp, align 8
  %framesp = getelementptr inbounds %ArchxExc, ptr %raw, i32 0, i32 3
  store ptr null, ptr %framesp, align 8
  ret ptr %raw
}

define private fastcc ptr @archx_exc_clone(ptr %e) nounwind {
entry:
  %isnull = icmp eq ptr %e, null
  br i1 %isnull, label %done, label %inc
inc:
  %rp = getelementptr inbounds %ArchxExc, ptr %e, i32 0, i32 1
  %n = load i64, ptr %rp, align 8
  %n1 = add i64 %n, 1
  store i64 %n1, ptr %rp, align 8
  br label %done
done:
  %res = phi ptr [ null, %entry ], [ %e, %inc ]
  ret ptr %res
}

define private fastcc void @archx_exc_drop(ptr %e) nounwind {
entry:
  %isnull = icmp eq ptr %e, null
  br i1 %isnull, label %done, label %dec
dec:
  %rp = getelementptr inbounds %ArchxExc, ptr %e, i32 0, i32 1
  %n = load i64, ptr %rp, align 8
  %n1 = sub i64 %n, 1
  store i64 %n1, ptr %rp, align 8
  %zero = icmp sle i64 %n1, 0
  br i1 %zero, label %freeframes, label %done
freeframes:
  %fp = getelementptr inbounds %ArchxExc, ptr %e, i32 0, i32 3
  %head = load ptr, ptr %fp, align 8
  br label %floop
floop:
  %cur = phi ptr [ %head, %freeframes ], [ %next, %fbody ]
  %fnull = icmp eq ptr %cur, null
  br i1 %fnull, label %freeexc, label %fbody
fbody:
  %nextp = getelementptr inbounds %ArchxExcFrame, ptr %cur, i32 0, i32 3
  %next = load ptr, ptr %nextp, align 8
  call void @free(ptr %cur)
  br label %floop
freeexc:
  %msgp = getelementptr inbounds %ArchxExc, ptr %e, i32 0, i32 2
  %msg = load %ArchxStr, ptr %msgp, align 8
  call fastcc void @archx_str_drop(%ArchxStr %msg)
  call void @free(ptr %e)
  br label %done
done:
  ret void
}

define private fastcc void @archx_exc_push_frame(ptr %e, ptr %file, ptr %func, i64 %line) nounwind {
entry:
  %isnull = icmp eq ptr %e, null
  br i1 %isnull, label %done, label %alloc
alloc:
  %raw = call noalias align 8 ptr @malloc(i64 32)
  %isnull2 = icmp eq ptr %raw, null
  br i1 %isnull2, label %oom, label %fill
oom:
  call void @archx_oom_fail()
  unreachable
fill:
  store ptr %file, ptr %raw, align 8
  %p1 = getelementptr inbounds %ArchxExcFrame, ptr %raw, i32 0, i32 1
  store ptr %func, ptr %p1, align 8
  %p2 = getelementptr inbounds %ArchxExcFrame, ptr %raw, i32 0, i32 2
  store i64 %line, ptr %p2, align 8
  %hp = getelementptr inbounds %ArchxExc, ptr %e, i32 0, i32 3
  %head = load ptr, ptr %hp, align 8
  %p3 = getelementptr inbounds %ArchxExcFrame, ptr %raw, i32 0, i32 3
  store ptr %head, ptr %p3, align 8
  store ptr %raw, ptr %hp, align 8
  br label %done
done:
  ret void
}

"#,
        );
        helpers.push_str(
            r#"define private fastcc %ArchxStr @archx_exc_to_str(ptr %e) nounwind {
entry:
  %isnull = icmp eq ptr %e, null
  br i1 %isnull, label %empty, label %load
empty:
  ret %ArchxStr zeroinitializer
load:
  %mp = getelementptr inbounds %ArchxExc, ptr %e, i32 0, i32 2
  %m = load %ArchxStr, ptr %mp, align 8
  %c = call fastcc %ArchxStr @archx_str_clone(%ArchxStr %m)
  ret %ArchxStr %c
}

; AX-060: `type(e)` on a caught exception returns its real class name, not the static
; `Exception` base. Names are short ASCII literals from the exception table.
define private fastcc %ArchxStr @archx_exc_type_name(ptr %e) nounwind {
entry:
  %kind = load i64, ptr %e, align 8
  %name = call fastcc ptr @archx_exc_class_name(i64 %kind)
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %inext, %cont ]
  %p = getelementptr i8, ptr %name, i64 %i
  %c = load i8, ptr %p, align 1
  %z = icmp eq i8 %c, 0
  br i1 %z, label %done, label %cont
cont:
  %inext = add nuw nsw i64 %i, 1 ; archx.proof kind=loop-bound value=%inext site=runtime detail=exception type name is a static NUL-terminated literal well below MAX_ARRAY_LEN (2^47); +1 fits i64
  br label %loop
done:
  %s = call fastcc %ArchxStr @archx_str_from_slice(ptr %name, i64 %i, ptr null)
  ret %ArchxStr %s
}

"#,
        );

        // ---- stderr writer + uncaught traceback printer ------------------------------------
        if self.target.is_windows() {
            helpers.push_str(
                r#"define private fastcc ptr @archx_exc_stderr() nounwind {
entry:
  %f = call ptr @__acrt_iob_func(i32 2)
  ret ptr %f
}

"#,
            );
        } else {
            let global = self.std_stream_global("stderr");
            helpers.push_str(&format!(
                "define private fastcc ptr @archx_exc_stderr() nounwind {{\nentry:\n  %f = load ptr, ptr @{global}, align 8\n  ret ptr %f\n}}\n\n"
            ));
        }
        helpers.push_str(
            r#"define private fastcc void @archx_exc_write_cstr(ptr %s, ptr %f) nounwind {
entry:
  %r = call i32 @fputs(ptr %s, ptr %f)
  ret void
}

define private fastcc void @archx_exc_write_str(%ArchxStr %s, ptr %f) nounwind {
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
  %r = call i64 @fwrite(ptr %data, i64 1, i64 %len, ptr %f)
  ret void
}

define private fastcc void @archx_exc_print_uncaught(ptr %e) nounwind {
entry:
  %isnull = icmp eq ptr %e, null
  br i1 %isnull, label %done, label %go
go:
  %st = call fastcc ptr @archx_exc_stderr()
  call fastcc void @archx_exc_write_cstr(ptr @.exc.hdr, ptr %st)
  %fp = getelementptr inbounds %ArchxExc, ptr %e, i32 0, i32 3
  %head = load ptr, ptr %fp, align 8
  br label %floop
floop:
  %cur = phi ptr [ %head, %go ], [ %next, %fbody ]
  %fnull = icmp eq ptr %cur, null
  br i1 %fnull, label %print_exc, label %fbody
fbody:
  %filep = getelementptr inbounds %ArchxExcFrame, ptr %cur, i32 0, i32 0
  %file = load ptr, ptr %filep, align 8
  %funcp = getelementptr inbounds %ArchxExcFrame, ptr %cur, i32 0, i32 1
  %func = load ptr, ptr %funcp, align 8
  %linep = getelementptr inbounds %ArchxExcFrame, ptr %cur, i32 0, i32 2
  %line = load i64, ptr %linep, align 8
  call fastcc void @archx_exc_write_cstr(ptr @.exc.fileprefix, ptr %st)
  call fastcc void @archx_exc_write_cstr(ptr %file, ptr %st)
  call fastcc void @archx_exc_write_cstr(ptr @.exc.lineprefix, ptr %st)
  %nr = call i32 (ptr, ptr, ...) @fprintf(ptr %st, ptr @.exc.fmt.ll, i64 %line)
  call fastcc void @archx_exc_write_cstr(ptr @.exc.infunc, ptr %st)
  call fastcc void @archx_exc_write_cstr(ptr %func, ptr %st)
  call fastcc void @archx_exc_write_cstr(ptr @.exc.nl, ptr %st)
  %nextp = getelementptr inbounds %ArchxExcFrame, ptr %cur, i32 0, i32 3
  %next = load ptr, ptr %nextp, align 8
  br label %floop
print_exc:
  %kp = load i64, ptr %e, align 8
  %cname = call fastcc ptr @archx_exc_class_name(i64 %kp)
  call fastcc void @archx_exc_write_cstr(ptr %cname, ptr %st)
  %mp = getelementptr inbounds %ArchxExc, ptr %e, i32 0, i32 2
  %msg = load %ArchxStr, ptr %mp, align 8
  %mw0 = extractvalue %ArchxStr %msg, 0
  %mlen = and i64 %mw0, 4294967295
  %hasmsg = icmp ugt i64 %mlen, 0
  br i1 %hasmsg, label %withmsg, label %endline
withmsg:
  call fastcc void @archx_exc_write_cstr(ptr @.exc.colon, ptr %st)
  call fastcc void @archx_exc_write_str(%ArchxStr %msg, ptr %st)
  br label %endline
endline:
  call fastcc void @archx_exc_write_cstr(ptr @.exc.nl, ptr %st)
  call fastcc void @archx_exc_drop(ptr %e)
  call void @exit(i32 1)
  unreachable
done:
  ret void
}

"#,
        );
        emit_referenced_segments(out, &helpers, &self.referenced_helpers);
    }
}
