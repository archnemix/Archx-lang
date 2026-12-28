//! Enum-aware type resolution (`Type::Enum` vs struct disambiguation) and enum layout
//! computation (`compute_enum_layouts`).
//!
//! Split out of `tuples_enums.rs`: after parsing, a user-written name in type position can be a
//! struct or an enum; `resolve_*` rewrites the program's type annotations once the enum set is
//! known, and `compute_enum_layouts` fixes each enum's payload-word layout for codegen.

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diag::{Diagnostic, Result};

use super::*;

pub(super) fn resolve_program_types(raw: &Program, enum_names: &HashSet<String>) -> Program {
    Program {
        dialect: raw.dialect,
        imports: raw.imports.clone(),
        structs: raw
            .structs
            .iter()
            .map(|s| StructDef {
                name: s.name.clone(),
                type_params: s.type_params.clone(),
                is_pub: s.is_pub,
                bases: s.bases.clone(),
                is_class: s.is_class,
                fields: s
                    .fields
                    .iter()
                    .map(|f| Param {
                        name: f.name.clone(),
                        ty: resolve_ty(&f.ty, enum_names),
                        default: None,
                        kind: ParamKind::Normal,
                    })
                    .collect(),
                methods: s
                    .methods
                    .iter()
                    .map(|m| resolve_func(m, enum_names))
                    .collect(),
                span: s.span,
            })
            .collect(),
        traits: raw
            .traits
            .iter()
            .map(|t| TraitDef {
                name: t.name.clone(),
                bases: t.bases.clone(),
                methods: t
                    .methods
                    .iter()
                    .map(|m| TraitMethod {
                        name: m.name.clone(),
                        params: m
                            .params
                            .iter()
                            .map(|p| Param {
                                name: p.name.clone(),
                                ty: resolve_ty(&p.ty, enum_names),
                                default: None,
                                kind: ParamKind::Normal,
                            })
                            .collect(),
                        ret: m.ret.as_ref().map(|ty| resolve_ty(ty, enum_names)),
                        span: m.span,
                    })
                    .collect(),
                is_pub: t.is_pub,
                span: t.span,
            })
            .collect(),
        enums: raw
            .enums
            .iter()
            .map(|e| EnumDef {
                name: e.name.clone(),
                is_pub: e.is_pub,
                variants: e
                    .variants
                    .iter()
                    .map(|v| EnumVariant {
                        name: v.name.clone(),
                        fields: v.fields.iter().map(|t| resolve_ty(t, enum_names)).collect(),
                        span: v.span,
                    })
                    .collect(),
                span: e.span,
            })
            .collect(),
        funcs: raw
            .funcs
            .iter()
            .map(|f| resolve_func(f, enum_names))
            .collect(),
        externs: raw
            .externs
            .iter()
            .map(|e| crate::ast::ExternDecl {
                name: e.name.clone(),
                params: e
                    .params
                    .iter()
                    .map(|p| Param {
                        name: p.name.clone(),
                        ty: resolve_ty(&p.ty, enum_names),
                        default: None,
                        kind: ParamKind::Normal,
                    })
                    .collect(),
                ret: e.ret.as_ref().map(|t| resolve_ty(t, enum_names)),
                param_owned: e.param_owned.clone(),
                safety: e.safety.clone(),
                span: e.span,
            })
            .collect(),
        consts: raw
            .consts
            .iter()
            .map(|c| GlobalConst {
                name: c.name.clone(),
                ty: c.ty.as_ref().map(|t| resolve_ty(t, enum_names)),
                value: c.value.clone(),
                is_pub: c.is_pub,
                span: c.span,
            })
            .collect(),
    }
}

fn resolve_func(f: &Func, enum_names: &HashSet<String>) -> Func {
    Func {
        name: f.name.clone(),
        type_params: f.type_params.clone(),
        is_pub: f.is_pub,
        is_script_main: f.is_script_main,
        params: f
            .params
            .iter()
            .map(|p| Param {
                name: p.name.clone(),
                ty: resolve_ty(&p.ty, enum_names),
                // Defaults survive type resolution: they are evaluated at the call site.
                default: p.default.clone(),
                kind: p.kind,
            })
            .collect(),
        ret: f.ret.as_ref().map(|t| resolve_ty(t, enum_names)),
        body: f
            .body
            .iter()
            .map(|s| resolve_stmt(s, enum_names))
            .collect(),
        globals: f.globals.clone(),
        abi: f.abi,
        safety: f.safety.clone(),
        span: f.span,
    }
}

pub(super) fn resolve_ty(ty: &Type, enum_names: &HashSet<String>) -> Type {
    match ty {
        Type::Struct(name) if enum_names.contains(name) => Type::Enum(name.clone()),
        Type::Array(inner) => Type::Array(Box::new(resolve_ty(inner, enum_names))),
        Type::Optional(inner) => Type::Optional(Box::new(resolve_ty(inner, enum_names))),
        Type::Result { ok, err } => Type::Result {
            ok: Box::new(resolve_ty(ok, enum_names)),
            err: Box::new(resolve_ty(err, enum_names)),
        },
        Type::Tuple(items) => {
            Type::Tuple(items.iter().map(|t| resolve_ty(t, enum_names)).collect())
        }
        Type::Dict(k, v) => Type::Dict(
            Box::new(resolve_ty(k, enum_names)),
            Box::new(resolve_ty(v, enum_names)),
        ),
        Type::Set(inner) => Type::Set(Box::new(resolve_ty(inner, enum_names))),
        Type::Fn { params, ret } => Type::Fn {
            params: params.iter().map(|t| resolve_ty(t, enum_names)).collect(),
            ret: Box::new(resolve_ty(ret, enum_names)),
        },
        Type::GenericInst { name, args } => Type::GenericInst {
            name: name.clone(),
            args: args.iter().map(|t| resolve_ty(t, enum_names)).collect(),
        },
        other => other.clone(),
    }
}

fn resolve_stmt(stmt: &Stmt, enum_names: &HashSet<String>) -> Stmt {
    let kind = match &stmt.kind {
        StmtKind::LocalFunc(func) => {
            let inner = resolve_func(func, enum_names);
            StmtKind::LocalFunc(Box::new(inner))
        }
        StmtKind::Let { name, ty, value } => StmtKind::Let {
            name: name.clone(),
            ty: ty.as_ref().map(|t| resolve_ty(t, enum_names)),
            value: value.clone(),
        },
        StmtKind::If {
            cond,
            then_body,
            else_body,
        } => StmtKind::If {
            cond: cond.clone(),
            then_body: then_body
                .iter()
                .map(|s| resolve_stmt(s, enum_names))
                .collect(),
            else_body: else_body
                .as_ref()
                .map(|b| b.iter().map(|s| resolve_stmt(s, enum_names)).collect()),
        },
        StmtKind::While {
            cond,
            body,
            else_body,
        } => StmtKind::While {
            cond: cond.clone(),
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
            else_body: else_body
                .as_ref()
                .map(|eb| eb.iter().map(|s| resolve_stmt(s, enum_names)).collect()),
        },
        StmtKind::For {
            var,
            start,
            end,
            step,
            body,
            else_body,
        } => StmtKind::For {
            var: var.clone(),
            start: start.clone(),
            end: end.clone(),
            step: step.clone(),
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
            else_body: else_body.as_ref().map(|eb| {
                eb.iter().map(|s| resolve_stmt(s, enum_names)).collect()
            }),
        },
        StmtKind::ForEach {
            var,
            iter,
            body,
            else_body,
        } => StmtKind::ForEach {
            var: var.clone(),
            iter: iter.clone(),
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
            else_body: else_body.as_ref().map(|eb| {
                eb.iter().map(|s| resolve_stmt(s, enum_names)).collect()
            }),
        },
        StmtKind::ForEnumerate {
            idx_var,
            elem_var,
            iter,
            start,
            body,
            else_body,
        } => StmtKind::ForEnumerate {
            idx_var: idx_var.clone(),
            elem_var: elem_var.clone(),
            iter: iter.clone(),
            start: start.clone(),
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
            else_body: else_body.as_ref().map(|eb| {
                eb.iter().map(|s| resolve_stmt(s, enum_names)).collect()
            }),
        },
        StmtKind::ForDictItems {
            key_var,
            val_var,
            dict,
            body,
            else_body,
        } => StmtKind::ForDictItems {
            key_var: key_var.clone(),
            val_var: val_var.clone(),
            dict: dict.clone(),
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
            else_body: else_body.as_ref().map(|eb| {
                eb.iter().map(|s| resolve_stmt(s, enum_names)).collect()
            }),
        },
        StmtKind::ForZip {
            vars,
            iters,
            body,
            else_body,
        } => StmtKind::ForZip {
            vars: vars.clone(),
            iters: iters.clone(),
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
            else_body: else_body.as_ref().map(|eb| {
                eb.iter().map(|s| resolve_stmt(s, enum_names)).collect()
            }),
        },
        StmtKind::ForTupleUnpack {
            vars,
            iter,
            body,
            else_body,
        } => StmtKind::ForTupleUnpack {
            vars: vars.clone(),
            iter: iter.clone(),
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
            else_body: else_body.as_ref().map(|eb| {
                eb.iter().map(|s| resolve_stmt(s, enum_names)).collect()
            }),
        },
        StmtKind::Region { body } => StmtKind::Region {
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
        },
        StmtKind::Try {
            body,
            handlers,
            else_body,
            finally_body,
        } => StmtKind::Try {
            body: body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
            handlers: handlers
                .iter()
                .map(|h| ExceptHandler {
                    types: h.types.clone(),
                    name: h.name.clone(),
                    body: h.body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
                    span: h.span,
                })
                .collect(),
            else_body: else_body
                .as_ref()
                .map(|b| b.iter().map(|s| resolve_stmt(s, enum_names)).collect()),
            finally_body: finally_body
                .as_ref()
                .map(|b| b.iter().map(|s| resolve_stmt(s, enum_names)).collect()),
        },
        StmtKind::Raise { exc } => StmtKind::Raise { exc: exc.clone() },
        StmtKind::Match { subject, cases } => StmtKind::Match {
            subject: subject.clone(),
            cases: cases
                .iter()
                .map(|c| MatchCase {
                    pattern: c.pattern.clone(),
                    guard: c.guard.clone(),
                    body: c.body.iter().map(|s| resolve_stmt(s, enum_names)).collect(),
                    span: c.span,
                })
                .collect(),
        },
        other => other.clone(),
    };
    Stmt {
        kind,
        origin: stmt.origin,
    }
}

pub(super) fn compute_enum_layouts(
    defs: &[EnumDef],
    structs: &HashMap<String, Vec<Param>>,
    enum_defs: &HashMap<String, EnumDef>,
) -> Result<HashMap<String, EnumInfo>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Visiting,
        Visited,
    }
    let mut state: HashMap<String, State> = HashMap::new();
    let mut layouts: HashMap<String, EnumInfo> = HashMap::new();

    fn type_slots(
        ty: &Type,
        structs: &HashMap<String, Vec<Param>>,
        enum_defs: &HashMap<String, EnumDef>,
        state: &mut HashMap<String, State>,
        layouts: &mut HashMap<String, EnumInfo>,
    ) -> Result<usize> {
        match ty {
            Type::Void => Ok(0),
            Type::Bool
            | Type::Int
            | Type::Float
            | Type::Dict(_, _)
            | Type::Set(_)
            | Type::Ptr
            | Type::CStr
            | Type::Exception => Ok(1),
            Type::Str => Ok(2),
            Type::BigInt => Ok(2),
            Type::Array(_) | Type::Any => Ok(3),
            Type::Optional(inner) => {
                Ok(1 + type_slots(inner, structs, enum_defs, state, layouts)?)
            }
            Type::Result { ok, err } => {
                let ok_slots = type_slots(ok, structs, enum_defs, state, layouts)?;
                let err_slots = type_slots(err, structs, enum_defs, state, layouts)?;
                Ok(1 + ok_slots.max(err_slots))
            }
            Type::Tuple(items) => {
                if items.is_empty() {
                    Ok(1)
                } else {
                    let mut sum = 0usize;
                    for t in items {
                        sum += type_slots(t, structs, enum_defs, state, layouts)?;
                    }
                    Ok(sum.max(1))
                }
            }
            Type::Struct(sname) => {
                let mut sum = 0usize;
                if let Some(fs) = structs.get(sname) {
                    for f in fs {
                        sum += type_slots(&f.ty, structs, enum_defs, state, layouts)?;
                    }
                }
                Ok(sum.max(1))
            }
            Type::Enum(ename) => {
                build_enum(ename, structs, enum_defs, state, layouts)?;
                Ok(1 + layouts[ename].payload_words)
            }
            // Generic instantiations are monomorphized into concrete structs before
            // code generation, so a surviving `GenericInst` is treated as opaque.
            Type::Fn { .. } => Ok(1),
            Type::GenericInst { .. } => Ok(1),
        }
    }

    fn build_enum(
        ename: &str,
        structs: &HashMap<String, Vec<Param>>,
        enum_defs: &HashMap<String, EnumDef>,
        state: &mut HashMap<String, State>,
        layouts: &mut HashMap<String, EnumInfo>,
    ) -> Result<()> {
        match state.get(ename).copied() {
            Some(State::Visited) => return Ok(()),
            Some(State::Visiting) => {
                return Err(Diagnostic::new(
                    format!("recursive enum `{ename}` has infinite size"),
                    enum_defs[ename].span,
                ));
            }
            None => {}
        }
        state.insert(ename.to_string(), State::Visiting);
        let edef = &enum_defs[ename];
        let mut variants = Vec::with_capacity(edef.variants.len());
        let mut max_words = 0usize;
        for v in &edef.variants {
            let mut offsets = Vec::with_capacity(v.fields.len());
            let mut cur = 0usize;
            for fty in &v.fields {
                if *fty == Type::Void {
                    return Err(Diagnostic::new(
                        format!("variant `{}.{}` field cannot be `void`", ename, v.name),
                        v.span,
                    ));
                }
                offsets.push(cur);
                cur += type_slots(fty, structs, enum_defs, state, layouts)?;
            }
            if cur > max_words {
                max_words = cur;
            }
            variants.push((v.name.clone(), v.fields.clone(), offsets));
        }
        layouts.insert(
            ename.to_string(),
            EnumInfo {
                variants,
                payload_words: max_words,
            },
        );
        state.insert(ename.to_string(), State::Visited);
        Ok(())
    }

    for d in defs {
        build_enum(&d.name, structs, enum_defs, &mut state, &mut layouts)?;
    }
    Ok(layouts)
}
