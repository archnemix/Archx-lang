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
