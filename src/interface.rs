//! AX-032: module interface files (`.axi`).
//!
//! An interface file captures everything another module needs to compile *against* this one and
//! nothing more: the dialect, and the exact signatures and layouts of the `pub` definitions
//! (AX-031 makes everything else private). Function bodies, private helpers, script statements —
//! none of them appear, which is the point: **editing a body does not change the interface**, so
//! a dependent module only rebuilds when the contract it compiles against actually changes.
//!
//! The file is text, deterministic (declaration order, no timestamps or paths), and stamped with
//! a hash of its own contents so a build system can compare interfaces by hash instead of by
//! timestamp. Versioned (`# archx interface v1`) so a newer compiler can reject a stale format
//! instead of misreading it.
//!
//! Scope of the v1 format: generic templates are serialized as written (`fn ident[T](x: T)`),
//! parameter defaults serialize when they are literals (a runtime default expression is marked
//! `# default is a runtime expression` — evaluating it at the consumer's call site arrives with
//! cross-module codegen, AX-034), and a module's own imports are not recorded (cross-module types
//! become meaningful when consumers link, AX-033/034).

use crate::ast::{ExprKind, GlobalConst, ParamKind, Program, StructDef};

/// Renders the `.axi` interface for a parsed module. The `module` name is the resolver's dotted
/// convention (`resolve::dotted_of`), so the interface names the module exactly the way importers
/// and the codegen's mangled symbols do.
pub(crate) fn render_interface(program: &Program, module: &str) -> String {
    let mut body = String::new();
    body.push_str(&format!("# module: {module}\n"));
    body.push_str(&format!(
        "# dialect: {}, version={}\n",
        program.dialect.dialect.name(),
        program.dialect.version
    ));

    for c in &program.consts {
        if c.is_pub {
            render_const(&mut body, c);
        }
    }
    for s in &program.structs {
        if s.is_pub {
            render_struct(&mut body, s);
        }
    }
    for e in &program.enums {
        if !e.is_pub {
            continue;
        }
        body.push_str(&format!("pub enum {}:\n", e.name));
        for v in &e.variants {
            if v.fields.is_empty() {
                body.push_str(&format!("    {}\n", v.name));
            } else {
                let fields = v
                    .fields
                    .iter()
                    .map(|t| t.name())
                    .collect::<Vec<_>>()
                    .join(", ");
                body.push_str(&format!("    {}({fields})\n", v.name));
            }
        }
    }
    for f in &program.funcs {
        if !f.is_pub {
            continue;
        }
        let type_params = if f.type_params.is_empty() {
            String::new()
        } else {
            format!("[{}]", f.type_params.join(", "))
        };
        let mut runtime_default_params: Vec<&str> = Vec::new();
        let params = f
            .params
            .iter()
            .map(|p| {
                let mut text = match p.kind {
                    ParamKind::Normal => format!("{}: {}", p.name, p.ty.name()),
                    ParamKind::KwOnly => format!("{}: {}", p.name, p.ty.name()),
                    ParamKind::VarArgs => format!("*{}: {}", p.name, p.ty.name()),
                    ParamKind::KwArgs => format!("**{}: {}", p.name, p.ty.name()),
                };
                if let Some(default) = &p.default {
                    match render_literal(&default.kind) {
                        Some(lit) => text.push_str(&format!(" = {lit}")),
                        // AX-032: never put a `#` comment inline - it would swallow the closing
                        // `)`, return type and later parameters. Record the omission on its own
                        // comment line above the signature instead.
                        None => runtime_default_params.push(&p.name),
                    }
                }
                text
            })
            .collect::<Vec<_>>()
            .join(", ");
        let ret = match &f.ret {
            Some(ty) => format!(" -> {}", ty.name()),
            None => String::new(),
        };
        if !runtime_default_params.is_empty() {
            body.push_str(&format!(
                "# runtime default omitted for: {}\n",
                runtime_default_params.join(", ")
            ));
        }
        body.push_str(&format!("pub fn {}{type_params}({params}){ret}\n", f.name));
    }

    let mut out = String::from("# archx interface v1\n");
    // The stamp covers the body only: a body edit that leaves the contract untouched produces a
    // byte-identical file, and two different contracts never share a stamp.
    out.push_str(&format!("# hash: {:016x}\n", fnv1a64(&body)));
    out.push_str(&body);
    out
}

/// FNV-1a 64-bit: no dependency, stable across platforms and compiler versions, and more than
/// enough to distinguish "this interface changed" from "only its timestamp did". Also used for
/// the object-cache keys of separate compilation (AX-033).
pub(crate) fn fnv1a64(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn render_const(out: &mut String, c: &GlobalConst) {
    let ty = c
        .ty
        .as_ref()
        .map(|t| format!(": {}", t.name()))
        .unwrap_or_default();
    match render_literal(&c.value.kind) {
        Some(value) => out.push_str(&format!("pub {}{ty} = {value}\n", c.name)),
        // A module constant is a literal tree by construction (the parser folds nothing else),
        // so this is a belt-and-braces fallback, not a path a source file can reach.
        None => out.push_str(&format!("pub {}{ty} # value is not a literal\n", c.name)),
    }
}

fn render_struct(out: &mut String, s: &StructDef) {
    let type_params = if s.type_params.is_empty() {
        String::new()
    } else {
        format!("[{}]", s.type_params.join(", "))
    };
    out.push_str(&format!("pub class {}{type_params}:\n", s.name));
    // Field order is the layout: the consumer's codegen must agree with the producer's, so the
    // interface records fields exactly as declared.
    for field in &s.fields {
        out.push_str(&format!("    {}: {}\n", field.name, field.ty.name()));
    }
    // Methods ride with the struct's `pub` (AX-031); the consumer needs their signatures.
    for m in &s.methods {
        let params = m
            .params
            .iter()
            .map(|p| format!("{}: {}", p.name, p.ty.name()))
            .collect::<Vec<_>>()
            .join(", ");
        let ret = match &m.ret {
            Some(ty) => format!(" -> {}", ty.name()),
            None => String::new(),
        };
        out.push_str(&format!("    def {}({params}){ret}\n", m.name));
    }
}

/// A literal as source text, or `None` for anything that is not a literal tree. Floats render
/// with `{:?}` so `1.0` keeps its decimal point and cannot be misread as an `int`.
fn render_literal(expr: &ExprKind) -> Option<String> {
    match expr {
        ExprKind::Int(v) => Some(v.to_string()),
        ExprKind::BigInt(text) => Some(text.clone()),
        ExprKind::Float(v) => Some(format!("{v:?}")),
        ExprKind::Bool(v) => Some(if *v { "True".to_string() } else { "False".to_string() }),
        ExprKind::NoneLit => Some("None".to_string()),
        ExprKind::Str(s) => Some(render_string_literal(s)),
        ExprKind::TupleLit(items) | ExprKind::ArrayLit(items) | ExprKind::SetLit(items) => {
            let (open, close) = match expr {
                ExprKind::TupleLit(_) => ("(", ")"),
                ExprKind::ArrayLit(_) => ("[", "]"),
                _ => ("{", "}"),
            };
            let parts: Option<Vec<String>> = items.iter().map(|e| render_literal(&e.kind)).collect();
            Some(format!("{open}{}{close}", parts?.join(", ")))
        }
        ExprKind::DictLit(pairs) => {
            let parts: Option<Vec<String>> = pairs
                .iter()
                .map(|(k, v)| Some(format!("{}: {}", render_literal(&k.kind)?, render_literal(&v.kind)?)))
                .collect();
            Some(format!("{{{}}}", parts?.join(", ")))
        }
        _ => None,
    }
}

/// A string literal re-quoted for the interface file (only the escapes the parser also accepts).
fn render_string_literal(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn interface_of(src: &str) -> String {
        let toks = Lexer::new(src).tokenize().unwrap();
        let prog = Parser::new(toks, crate::dialect::Dialect::Compat)
            .parse_program()
            .unwrap();
        let mut prog = prog;
        prog.dialect = crate::dialect::DialectSpec {
            dialect: crate::dialect::Dialect::Compat,
            version: 1,
            source: crate::dialect::DialectSource::Directive,
        };
        render_interface(&prog, "util")
    }

    #[test]
    fn only_pub_definitions_appear() {
        let axi = interface_of(concat!(
            "pub fn answer() -> int:\n    return 42\n\n",
            "def helper():\n    print('secret')\n\n",
            "class Private:\n    x: int\n",
        ));
        assert!(axi.contains("pub fn answer() -> int"), "{axi}");
        assert!(!axi.contains("helper"), "{axi}");
        assert!(!axi.contains("Private"), "{axi}");
    }

    #[test]
    fn editing_a_body_does_not_change_the_interface() {
        // The AX-032 acceptance property, unit-level: a body edit is invisible to dependents.
        let before = interface_of("pub fn answer() -> int:\n    return 42\n");
        let after = interface_of("pub fn answer() -> int:\n    x = 6 * 7\n    return x\n");
        assert_eq!(before, after);
    }

    #[test]
    fn editing_a_signature_changes_the_hash() {
        let before = interface_of("pub fn answer() -> int:\n    return 42\n");
        let after = interface_of("pub fn answer(scale: int) -> int:\n    return 42 * scale\n");
        assert_ne!(before, after);
        let hash_of = |text: &str| {
            text.lines()
                .find(|l| l.starts_with("# hash: "))
                .unwrap()
                .to_string()
        };
        assert_ne!(hash_of(&before), hash_of(&after));
    }

    #[test]
    fn generic_templates_and_layouts_serialize_as_written() {
        let axi = interface_of(concat!(
            "pub fn ident[T](x: T) -> T:\n    return x\n\n",
            "pub class Point:\n    x: int\n    y: float\n\n    def move(self, dx: int) -> None:\n        pass\n\n",
            "pub enum Color:\n    Red\n    Custom(int, int, int)\n\n",
            "pub LIMIT: int = 100\n",
        ));
        assert!(axi.contains("pub fn ident[T](x: T) -> T"), "{axi}");
        assert!(axi.contains("pub class Point:"), "{axi}");
        assert!(axi.contains("    x: int"), "{axi}");
        // `self` carries the struct type into the interface: a consumer needs it to type calls.
        assert!(axi.contains("    def move(self: Point, dx: int) -> None"), "{axi}");
        assert!(axi.contains("    Custom(int, int, int)"), "{axi}");
        assert!(axi.contains("pub LIMIT: int = 100"), "{axi}");
        assert!(axi.starts_with("# archx interface v1\n# hash: "), "{axi}");
        assert!(axi.contains("# dialect: compat, version=1"), "{axi}");
    }

    #[test]
    fn literals_render_as_source_spelling() {
        let axi = interface_of(concat!(
            "pub PI: float = 3.5\n",
            "pub WHOLE: float = 1.0\n",
            "pub NAME = \"a\\\"b\"\n",
            "pub OK: bool = True\n",
            "pub NOTHING = None\n",
        ));
        assert!(axi.contains("pub PI: float = 3.5"), "{axi}");
        // `{:?}` keeps the decimal point: a float constant must not re-read as an int.
        assert!(axi.contains("pub WHOLE: float = 1.0"), "{axi}");
        assert!(axi.contains("pub NAME = \"a\\\"b\""), "{axi}");
        assert!(axi.contains("pub OK: bool = True"), "{axi}");
        assert!(axi.contains("pub NOTHING = None"), "{axi}");
    }

    #[test]
    fn rendering_is_deterministic() {
        let src = "pub fn f(x: int) -> int:\n    return x\n";
        assert_eq!(interface_of(src), interface_of(src));
    }

    #[test]
    fn runtime_defaults_do_not_corrupt_the_signature_line() {
        let axi = interface_of(concat!(
            "pub fn greet(name: str = \"world\", runtime: int = 1 + 2, pi: float = 3.14) -> str:\n",
            "    return name\n",
        ));
        let sig = axi
            .lines()
            .find(|line| line.starts_with("pub fn greet"))
            .expect("signature line");
        assert_eq!(
            sig,
            "pub fn greet(name: str = \"world\", runtime: int, pi: float = 3.14) -> str"
        );
        assert!(axi.contains("# runtime default omitted for: runtime"));
    }
}
