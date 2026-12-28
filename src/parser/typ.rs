//! Type grammar parsing: `int`, `list[int]`, `dict[k, v]`, unions, optionals, function
//! types. Methods on `Parser`.
use super::*;

impl Parser {
    pub(super) fn parse_type(&mut self) -> Result<Type> {
        self.enter_depth()?;
        let res = self.parse_type_union();
        self.depth -= 1;
        res
    }

    pub(super) fn parse_type_union(&mut self) -> Result<Type> {
        let mut ty = self.parse_type_inner()?;
        while self.check(&TokenKind::Pipe) {
            self.bump();
            let rhs = self.parse_type_inner()?;
            ty = match (ty, rhs) {
                (Type::Void, other) | (other, Type::Void) => match other {
                    Type::Void => Type::Void,
                    Type::Optional(inner) => Type::Optional(inner),
                    Type::Any => Type::Any,
                    concrete => Type::Optional(Box::new(concrete)),
                },
                (a, b) if a == b => a,
                _ => Type::Any,
            };
        }
        Ok(ty)
    }

    pub(super) fn parse_type_inner(&mut self) -> Result<Type> {
        let token = self.peek().clone();
        match &token.kind {
            TokenKind::LParen => {
                self.bump();
                if self.check(&TokenKind::RParen) {
                    self.bump();
                    return Ok(Type::Tuple(Vec::new()));
                }
                let first = self.parse_type()?;
                if self.check(&TokenKind::Comma) {
                    self.bump();
                    let mut elems = vec![first];
                    while !self.check(&TokenKind::RParen) {
                        elems.push(self.parse_type()?);
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RParen, "`)`")?;
                    Ok(Type::Tuple(elems))
                } else {
                    self.expect(TokenKind::RParen, "`)`")?;
                    Ok(first)
                }
            }
            TokenKind::LBracket => {
                self.bump();
                let elem = self.parse_type()?;
                if elem == Type::Void {
                    return Err(Diagnostic::new(
                        "array elements cannot have type `void` / `None`",
                        token.span,
                    ));
                }
                self.expect(TokenKind::RBracket, "`]`")?;
                Ok(Type::Array(Box::new(elem)))
            }
            TokenKind::NoneLit => {
                self.bump();
                Ok(Type::Void)
            }
            TokenKind::Ident(name) if name == "tuple" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let mut elems = Vec::new();
                    if !self.check(&TokenKind::RBracket) {
                        loop {
                            let t = self.parse_type()?;
                            if t == Type::Void {
                                return Err(Diagnostic::new(
                                    "tuple element cannot have type `void` / `None`",
                                    token.span,
                                ));
                            }
                            elems.push(t);
                            if self.check(&TokenKind::Comma) {
                                self.bump();
                                if self.check(&TokenKind::RBracket) {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    Ok(Type::Tuple(elems))
                } else {
                    Ok(Type::Any)
                }
            }
            TokenKind::Ident(name) if name == "Optional" => {
                self.bump();
                self.expect(TokenKind::LBracket, "`[` after `Optional`")?;
                let inner = self.parse_type()?;
                self.expect(TokenKind::RBracket, "`]`")?;
                if inner == Type::Void || inner == Type::Any {
                    Ok(inner)
                } else {
                    Ok(Type::Optional(Box::new(inner)))
                }
            }
            TokenKind::Ident(name) if name == "list" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let elem = self.parse_type()?;
                    if elem == Type::Void {
                        return Err(Diagnostic::new(
                            "list elements cannot have type `void` / `None`",
                            token.span,
                        ));
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    Ok(Type::Array(Box::new(elem)))
                } else {
                    Ok(Type::Array(Box::new(Type::Any)))
                }
            }
            TokenKind::Ident(name) if name == "dict" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let k = self.parse_type()?;
                    self.expect(TokenKind::Comma, "`,` between dict key and value types")?;
                    let v = self.parse_type()?;
                    if k == Type::Void || v == Type::Void {
                        return Err(Diagnostic::new(
                            "dict key/value types cannot be `void` / `None`",
                            token.span,
                        ));
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    Ok(Type::Dict(Box::new(k), Box::new(v)))
                } else {
                    Ok(Type::Dict(Box::new(Type::Any), Box::new(Type::Any)))
                }
            }
            TokenKind::Ident(name) if name == "set" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let elem = self.parse_type()?;
                    if elem == Type::Void {
                        return Err(Diagnostic::new(
                            "set elements cannot have type `void` / `None`",
                            token.span,
                        ));
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    Ok(Type::Set(Box::new(elem)))
                } else {
                    Ok(Type::Set(Box::new(Type::Any)))
                }
            }
            TokenKind::Ident(name) if name == "any" || name == "Any" => {
                self.bump();
                Ok(Type::Any)
            }
            TokenKind::Ident(name) if name == "int" => {
                self.bump();
                Ok(Type::Int)
            }
            // AX-044: accepted spellings in FFI signatures (`extern "C" fn puts(...) -> i32`);
            // Archx's machine integer is the same `int` type internally.
            TokenKind::Ident(name) if name == "i32" || name == "i64" => {
                self.bump();
                Ok(Type::Int)
            }
            TokenKind::Ident(name) if name == "ptr" || name == "cstr" => {
                if matches!(self.dialect, crate::dialect::Dialect::Compat) {
                    return Err(Diagnostic::new(
                        format!(
                            "`{name}` is native-only: a `compat` module promises CPython semantics \
                             and has no raw C pointers. Change the directive to `dialect=native`, \
                             or remove the annotation. See `archx explain E0802`"
                        ),
                        token.span,
                    ));
                }
                self.bump();
                Ok(if name == "ptr" { Type::Ptr } else { Type::CStr })
            }
            TokenKind::Ident(name) if name == "float" => {
                self.bump();
                Ok(Type::Float)
            }
            TokenKind::Ident(name) if name == "bool" => {
                self.bump();
                Ok(Type::Bool)
            }
            TokenKind::Ident(name) if name == "string" || name == "str" => {
                self.bump();
                Ok(Type::Str)
            }
            TokenKind::Ident(name) if name == "void" => {
                self.bump();
                Ok(Type::Void)
            }
            TokenKind::Ident(name) if name == "Result" => {
                // AX-048: native-only `Result[T, E]`. Two type arguments are mandatory; `None`
                // cannot be an arm because there would be no payload to lay out or return.
                if matches!(self.dialect, crate::dialect::Dialect::Compat) {
                    return Err(Diagnostic::new(
                        "`Result[T, E]` is native-only: a `compat` module raises Python exceptions \
                         instead of returning error values. Change the directive to `dialect=native`, \
                         or remove the annotation. See `archx explain E0802`",
                        token.span,
                    ));
                }
                self.bump();
                self.expect(TokenKind::LBracket, "`[` after `Result`")?;
                let ok = self.parse_type()?;
                self.expect(
                    TokenKind::Comma,
                    "`,` between the success and error types of `Result[T, E]`",
                )?;
                if self.check(&TokenKind::RBracket) {
                    return Err(Diagnostic::new(
                        "E0404: `Result[T, E]` requires both a success type and an error type",
                        token.span,
                    ));
                }
                let err = self.parse_type()?;
                if self.check(&TokenKind::Comma) {
                    return Err(Diagnostic::new(
                        "E0404: `Result[T, E]` takes exactly two type arguments",
                        token.span,
                    ));
                }
                self.expect(TokenKind::RBracket, "`]` after `Result[T, E]`")?;
                if ok == Type::Void || err == Type::Void {
                    return Err(Diagnostic::new(
                        "E0404: `Result[T, E]` cannot use `None` / `void` as its success or error type",
                        token.span,
                    ));
                }
                Ok(Type::Result {
                    ok: Box::new(ok),
                    err: Box::new(err),
                })
            }
            TokenKind::Ident(name) if name == "Fn" => {
                // AX-049: native first-class function type. Accepted spellings:
                //   Fn[[int, str], bool]   (list of parameter types)
                //   Fn[(int, str), bool]   (tuple of parameter types)
                //   Fn[int, bool]          (single parameter shorthand)
                //   Fn[[], None]           (zero parameters, void return)
                self.bump();
                self.expect(TokenKind::LBracket, "`[` after `Fn`")?;
                let mut params = Vec::new();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    if !self.check(&TokenKind::RBracket) {
                        loop {
                            params.push(self.parse_type()?);
                            if self.check(&TokenKind::Comma) {
                                self.bump();
                                if self.check(&TokenKind::RBracket) {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(TokenKind::RBracket, "`]` closing the parameter list of `Fn[...]`")?;
                } else if self.check(&TokenKind::LParen) {
                    self.bump();
                    if !self.check(&TokenKind::RParen) {
                        loop {
                            params.push(self.parse_type()?);
                            if self.check(&TokenKind::Comma) {
                                self.bump();
                                if self.check(&TokenKind::RParen) {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(TokenKind::RParen, "`)` closing the parameter list of `Fn[...]`")?;
                } else {
                    params.push(self.parse_type()?);
                }
                self.expect(
                    TokenKind::Comma,
                    "`,` between the parameter list and the return type of `Fn[...]`",
                )?;
                let ret = self.parse_type()?;
                if self.check(&TokenKind::Comma) {
                    return Err(Diagnostic::new(
                        "`Fn[...]` takes a parameter list and one return type (`Fn[[int], int]`)",
                        token.span,
                    ));
                }
                self.expect(TokenKind::RBracket, "`]` after `Fn[...]`")?;
                if params.contains(&Type::Void) {
                    return Err(Diagnostic::new(
                        "a function parameter cannot have type `void` / `None`",
                        token.span,
                    ));
                }
                Ok(Type::Fn {
                    params,
                    ret: Box::new(ret),
                })
            }
            TokenKind::Ident(name) if name == "Callable" => {
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    if self.check(&TokenKind::LBracket) {
                        self.bump();
                        while !self.check(&TokenKind::RBracket) {
                            let _ = self.parse_type()?;
                            if self.check(&TokenKind::Comma) {
                                self.bump();
                            } else {
                                break;
                            }
                        }
                        self.expect(TokenKind::RBracket, "`]`")?;
                    } else {
                        let _ = self.parse_type()?;
                    }
                    self.expect(TokenKind::Comma, "`,` in `Callable[[...], Ret]`")?;
                    let _ = self.parse_type()?;
                    self.expect(TokenKind::RBracket, "`]`")?;
                }
                Ok(Type::Any)
            }
            TokenKind::Ident(name) => {
                let sname = name.clone();
                self.bump();
                if self.check(&TokenKind::LBracket) {
                    self.bump();
                    let mut args = Vec::new();
                    while !self.check(&TokenKind::RBracket) {
                        args.push(self.parse_type()?);
                        if self.check(&TokenKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RBracket, "`]`")?;
                    if args.is_empty() {
                        return Err(Diagnostic::new(
                            format!("generic type `{sname}[...]` requires at least one type argument"),
                            token.span,
                        ));
                    }
                    Ok(Type::GenericInst { name: sname, args })
                } else {
                    Ok(Type::Struct(sname))
                }
            }
            _ => Err(Diagnostic::new(
                "expected a type (`int`, `float`, `bool`, `str`, `None`, `list[T]`, `[T]`, or class/struct name)",
                token.span,
            )),
        }
    }

}
