//! Value-semantics lvalue writeback for nested assignment targets and mutating method calls on
//! non-variable receivers (`d[k][i] = x`, `self.items.append(x)`, `self.meta[k] = v`).
//!
//! Archx containers are value types: evaluating a member/index expression yields a value, and
//! deep clones protect the source binding. Direct assignment lowering can write through the
//! storage of a local variable, but a nested place (`self.rows[i][j]`, `groups[key].append(v)`,
//! `parsed["items"][0]`) has to mutate an owned copy and then store that copy back into its
//! parent place. These helpers implement that read-clone-modify-writeback pattern using a
//! short-lived synthetic slot registered in a fresh lexical scope, so normal RAII drops and
//! compat exception unwinding still see every owned temporary.

use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::*;

impl Codegen {
    fn synthetic_var(&self, name: &str, span: Span) -> Expr {
        Expr {
            kind: ExprKind::Var(name.to_string()),
            origin: crate::ast::NodeOrigin::new(self.dialect, span),
        }
    }

    /// Converts an lvalue expression into the assignment target the parser would have produced.
    pub(super) fn assign_target_from_expr(expr: &Expr, span: Span) -> Result<AssignTarget> {
        match &expr.kind {
            ExprKind::Var(name) => Ok(AssignTarget::Var(name.clone())),
            ExprKind::Index { target, index } => Ok(AssignTarget::Index {
                target: target.clone(),
                index: index.clone(),
            }),
            ExprKind::Field { target, field } => Ok(AssignTarget::Field {
                target: target.clone(),
                field: field.clone(),
            }),
            ExprKind::Slice {
                target,
                start,
                stop,
                step,
            } => Ok(AssignTarget::Slice {
                target: target.clone(),
                start: start.clone(),
                stop: stop.clone(),
                step: step.clone(),
            }),
            _ => Err(Diagnostic::new(
                "cannot assign to this expression",
                span,
            )),
        }
    }

    /// Evaluates `expr` as an owned value suitable for a temporary slot: cloned when the type
    /// owns heap memory so mutating the temporary cannot alias/corrupt a parent container.
    pub(super) fn eval_owned_place_value(
        &mut self,
        expr: &Expr,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let (ty, raw) = self.eval_expr(expr, out)?;
        if ty == Type::Void {
            return Err(Diagnostic::new(
                "cannot use `None` as an assignment target value",
                expr.span,
            ));
        }
        let owned = if self.type_needs_drop(&ty) {
            if self.claim_stmt_temp(&raw) {
                raw
            } else {
                self.emit_clone_value(&ty, &raw, out)
            }
        } else {
            raw
        };
        Ok((ty, owned))
    }

    /// Runs `f` with `owned` stored in a fresh synthetic local variable named `__archx_place_N`
    /// (type `ty`), then emits the scope's RAII cleanup. The synthetic scope participates in
    /// compat exception unwinding exactly like a user scope.
    pub(super) fn with_place_temp<T, F>(
        &mut self,
        ty: &Type,
        owned: &str,
        out: &mut String,
        f: F,
    ) -> Result<T>
    where
        F: FnOnce(&mut Self, &str, &mut String) -> Result<T>,
    {
        let id = self.next_tmp;
        self.next_tmp += 1;
        let name = format!("__archx_place_{id}");
        let slot = self.next_slot("place.tmp");
        let ty_ir = ir_type(ty);
        let align = ir_align(ty);
        let _ = writeln!(self.allocas, "  {slot} = alloca {ty_ir}, align {align}");
        if self.is_compat() {
            let _ = writeln!(
                self.allocas,
                "  store {ty_ir} zeroinitializer, ptr {slot}, align {align}"
            );
        }
        let _ = writeln!(out, "  store {ty_ir} {owned}, ptr {slot}, align {align}");

        self.push_scope();
        if self.type_needs_drop(ty) {
            self.scopes
                .last_mut()
                .expect("place scope")
                .owned_buffers
                .push(DropTarget::TypedSlot {
                    ptr: slot.clone(),
                    ty: ty.clone(),
                });
        }
        self.scopes
            .last_mut()
            .expect("place scope")
            .vars
            .insert(
                name.clone(),
                VarEntry {
                    ty: ty.clone(),
                    storage: VarStorage::Slot(slot),
                    is_param: false,
                    region_depth: self.region_stack.len(),
                },
            );

        let result = f(self, &name, out);
        self.pop_scope_with_drops(out);
        result
    }

    fn writeback_temp_to_expr(
        &mut self,
        target_expr: &Expr,
        temp_name: &str,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        let target = Self::assign_target_from_expr(target_expr, span)?;
        let rhs = self.synthetic_var(temp_name, span);
        self.gen_assign(&target, None, &rhs, span, out)
    }

    fn field_base_is_direct(&self, base_expr: &Expr) -> bool {
        match &base_expr.kind {
            ExprKind::Var(_) => true,
            ExprKind::Index { target, .. } => matches!(target.kind, ExprKind::Var(_)),
            _ => false,
        }
    }

    pub(super) fn gen_index_place_writeback(
        &mut self,
        arr_expr: &Expr,
        index: &Expr,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        let (bty, owned) = self.eval_owned_place_value(arr_expr, out)?;
        if !matches!(
            bty,
            Type::Array(_) | Type::Dict(_, _) | Type::Any | Type::Str
        ) {
            return Err(Diagnostic::new(
                format!("cannot index into value of type `{}`", bty.name()),
                arr_expr.span,
            ));
        }
        self.with_place_temp(&bty, &owned, out, |cg, tmp, out| {
            let tmp_expr = cg.synthetic_var(tmp, span);
            let leaf = AssignTarget::Index {
                target: Box::new(tmp_expr),
                index: Box::new(index.clone()),
            };
            cg.gen_assign(&leaf, op, value, span, out)?;
            cg.writeback_temp_to_expr(arr_expr, tmp, span, out)
        })
    }

    pub(super) fn gen_field_place_writeback(
        &mut self,
        base_expr: &Expr,
        field: &str,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        let (bty, owned) = self.eval_owned_place_value(base_expr, out)?;
        if !matches!(bty, Type::Struct(_)) {
            return Err(Diagnostic::new(
                format!("cannot access field `{field}` on `{}`", bty.name()),
                span,
            ));
        }
        self.with_place_temp(&bty, &owned, out, |cg, tmp, out| {
            let tmp_expr = cg.synthetic_var(tmp, span);
            let leaf = AssignTarget::Field {
                target: Box::new(tmp_expr),
                field: field.to_string(),
            };
            cg.gen_assign(&leaf, op, value, span, out)?;
            cg.writeback_temp_to_expr(base_expr, tmp, span, out)
        })
    }

    /// Dispatch hook used by `gen_assign`: nested index/field targets go through a cloned
    /// temporary and are written back to their parent place; direct variable-rooted targets keep
    /// the existing fast lowering.
    pub(super) fn gen_assign_with_writeback(
        &mut self,
        target: &AssignTarget,
        op: Option<BinOp>,
        value: &Expr,
        span: Span,
        out: &mut String,
    ) -> Result<()> {
        match target {
            AssignTarget::Index {
                target: arr_expr,
                index,
            } if !matches!(arr_expr.kind, ExprKind::Var(_)) => {
                self.gen_index_place_writeback(arr_expr, index, op, value, span, out)
            }
            AssignTarget::Field {
                target: base_expr,
                field,
            } if !self.field_base_is_direct(base_expr) => {
                self.gen_field_place_writeback(base_expr, field, op, value, span, out)
            }
            _ => self.gen_assign_direct(target, op, value, span, out),
        }
    }

    /// Whether `method` is one of the mutating built-in methods that must be written back when
    /// called on a nested place rather than a local variable.
    fn builtin_mutating_method(method: &str) -> bool {
        matches!(
            method,
            "append"
                | "pop"
                | "clear"
                | "sort"
                | "reverse"
                | "extend"
                | "insert"
                | "remove"
                | "add"
                | "discard"
        )
    }

    /// Whether a method call on `target` needs the temp-clone-writeback path. Local variables
    /// keep their existing in-place paths; read-only methods on strings/dicts/classes keep the
    /// existing value evaluation path.
    pub(super) fn method_target_needs_writeback(
        &mut self,
        target: &Expr,
        method: &str,
    ) -> bool {
        if matches!(target.kind, ExprKind::Var(_)) {
            return false;
        }
        if !matches!(
            target.kind,
            ExprKind::Field { .. } | ExprKind::Index { .. }
        ) {
            return false;
        }
        match self.infer_ty(target) {
            Some(Type::Array(_)) => matches!(
                method,
                "append"
                    | "pop"
                    | "clear"
                    | "sort"
                    | "reverse"
                    | "extend"
                    | "insert"
                    | "remove"
            ),
            Some(Type::Dict(_, _)) => matches!(method, "clear" | "pop"),
            Some(Type::Set(_)) => {
                matches!(method, "add" | "remove" | "discard" | "clear" | "pop")
            }
            Some(Type::Struct(sname)) => self
                .methods
                .get(&(sname, method.to_string()))
                .is_some_and(|sig| sig.self_by_ptr),
            Some(Type::Any) => Self::builtin_mutating_method(method),
            Some(_) => false,
            // Unknown static type: only the known mutating built-in names can change a value.
            None => Self::builtin_mutating_method(method),
        }
    }

    /// Calls a mutating method on a nested place by cloning the receiver into a temp, invoking
    /// the ordinary method lowering on that temp local, and storing the modified temp back into
    /// the place. Any returned value is moved out before the temp is dropped.
    pub(super) fn gen_lvalue_method_writeback(
        &mut self,
        target: &Expr,
        method: &str,
        args: &[Expr],
        span: Span,
        out: &mut String,
    ) -> Result<(Type, String)> {
        let (ty, owned) = self.eval_owned_place_value(target, out)?;
        self.with_place_temp(&ty, &owned, out, |cg, tmp, out| {
            let tmp_expr = cg.synthetic_var(tmp, span);
            let (rty, rraw) = cg.gen_method_call(&tmp_expr, method, args, span, out)?;
            let captured = if rty == Type::Void {
                (Type::Void, String::new())
            } else if cg.type_needs_drop(&rty) {
                if cg.claim_stmt_temp(&rraw) {
                    (rty.clone(), rraw)
                } else {
                    let cloned = cg.emit_clone_value(&rty, &rraw, out);
                    (rty.clone(), cloned)
                }
            } else {
                (rty.clone(), rraw)
            };
            cg.writeback_temp_to_expr(target, tmp, span, out)?;
            if rty != Type::Void && cg.type_needs_drop(&captured.0) {
                cg.stmt_temps.push(TempDrop {
                    val: captured.1.clone(),
                    ty: captured.0.clone(),
                });
            }
            Ok(captured)
        })
    }
}
