//! Single source for the formal EBNF grammar (AX-113).
//!
//! The production table below is compiled into the compiler and rendered by `archx --grammar`;
//! `tools/grammar_gen.py` writes that output to `docs/GRAMMAR.md` and fails CI when it drifts.
//! `src/grammar/recognize.rs` interprets the same table over the real lexer's token stream, and
//! `archx --grammar-selftest` compares it with the real parser on dialect probes.
//!
//! Every syntactic production is annotated `[both]`, `[compat]` or `[native]`. A dialect-gated
//! production is unavailable when the recognizer runs in the other dialect, which is how the parser's
//! `if dialect == ...` rejections are represented without duplicating the whole grammar.

use crate::exceptions::CLASSES;

/// Which module dialect may use a production.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialectGate {
    Both,
    Compat,
    Native,
}

impl DialectGate {
    /// The annotation shown after the production name in the generated document.
    pub fn tag(self) -> &'static str {
        match self {
            DialectGate::Both => "both",
            DialectGate::Compat => "compat",
            DialectGate::Native => "native",
        }
    }

    /// Whether this production is available in `dialect`.
    pub fn allows(self, dialect: crate::dialect::Dialect) -> bool {
        match self {
            DialectGate::Both => true,
            DialectGate::Compat => dialect == crate::dialect::Dialect::Compat,
            DialectGate::Native => dialect == crate::dialect::Dialect::Native,
        }
    }
}

/// A terminal class (token categories from `src/token.rs`) or a literal spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Terminal {
    Ident,
    Int,
    BigInt,
    Float,
    String,
    FString,
    True,
    False,
    None,
    Newline,
    Indent,
    Dedent,
    Eof,
    /// A keyword, operator, or contextual identifier spelling. Contextual words (for example `pub`,
    /// `enum`, `match`, `int`) lex as `IDENT` and are matched by their exact text.
    Literal(&'static str),
    /// An `IDENT` that is not one of the contextual type-constructor spellings. Type dispatch in
    /// `src/parser/typ.rs` gives those spellings priority, so the generic `Name[...]` type production
    /// can only use every other identifier; this also keeps gated `Result`/`ptr`/`cstr` unavailable
    /// through the generic branch in compat.
    TypeCtor,
}

impl Terminal {
    /// How the terminal is printed in the EBNF document.
    pub fn render(&self) -> String {
        match self {
            Terminal::Ident => "IDENT".to_string(),
            Terminal::Int => "INT".to_string(),
            Terminal::BigInt => "BIGINT".to_string(),
            Terminal::Float => "FLOAT".to_string(),
            Terminal::String => "STRING".to_string(),
            Terminal::FString => "FSTRING".to_string(),
            Terminal::True => "TRUE".to_string(),
            Terminal::False => "FALSE".to_string(),
            Terminal::None => "NONE".to_string(),
            Terminal::Newline => "NEWLINE".to_string(),
            Terminal::Indent => "INDENT".to_string(),
            Terminal::Dedent => "DEDENT".to_string(),
            Terminal::Eof => "EOF".to_string(),
            Terminal::Literal(text) => format!("\"{text}\""),
            Terminal::TypeCtor => "TYPE_CTOR".to_string(),
        }
    }
}

/// EBNF expression tree: alternation, concatenation, optional `[x]`, repetition `{x}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sym {
    Nonterminal(&'static str),
    Terminal(Terminal),
    Sequence(Vec<Sym>),
    Choice(Vec<Sym>),
    Optional(Box<Sym>),
    Star(Box<Sym>),
}

impl Sym {
    /// Every nonterminal referenced by this expression.
    pub fn collect_nonterminals<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Sym::Nonterminal(name) => out.push(name),
            Sym::Terminal(_) => {}
            Sym::Sequence(items) | Sym::Choice(items) => {
                for item in items {
                    item.collect_nonterminals(out);
                }
            }
            Sym::Optional(inner) | Sym::Star(inner) => inner.collect_nonterminals(out),
        }
    }
}

/// One annotated production.
pub struct Production {
    pub group: &'static str,
    pub name: &'static str,
    pub gate: DialectGate,
    pub rhs: Sym,
    /// One-line explanation shown in the dialect-gating summary when `gate != Both`.
    pub note: &'static str,
}

/// The whole grammar: an ordered production table plus O(1) name lookup.
pub struct Grammar {
    pub productions: Vec<Production>,
}

impl Grammar {
    pub fn production(&self, name: &str) -> Option<&Production> {
        self.productions.iter().find(|prod| prod.name == name)
    }
}

// ---------------------------------------------------------------------------------------------
// Builder helpers used only by `build_grammar`.
// ---------------------------------------------------------------------------------------------

fn n(name: &'static str) -> Sym {
    Sym::Nonterminal(name)
}

fn t(term: Terminal) -> Sym {
    Sym::Terminal(term)
}

fn id() -> Sym {
    t(Terminal::Ident)
}

fn lit(text: &'static str) -> Sym {
    t(Terminal::Literal(text))
}

fn seq(items: Vec<Sym>) -> Sym {
    let mut flat = Vec::new();
    for item in items {
        match item {
            Sym::Sequence(inner) => flat.extend(inner),
            other => flat.push(other),
        }
    }
    Sym::Sequence(flat)
}

fn alt(items: Vec<Sym>) -> Sym {
    Sym::Choice(items)
}

fn opt(sym: Sym) -> Sym {
    Sym::Optional(Box::new(sym))
}

fn star(sym: Sym) -> Sym {
    Sym::Star(Box::new(sym))
}

fn rep(sym: Sym, sep: &'static str) -> Sym {
    seq(vec![sym.clone(), star(seq(vec![lit(sep), sym]))])
}

fn rep_opt_trailing(sym: Sym, sep: &'static str) -> Sym {
    seq(vec![rep(sym, sep), opt(lit(sep))])
}

fn nonempty(sym: Sym) -> Sym {
    seq(vec![sym.clone(), star(sym)])
}

fn line_end() -> Sym {
    alt(vec![lit(";"), t(Terminal::Newline)])
}

fn tuple_expr() -> Sym {
    rep(n("expr"), ",")
}

fn tuple_stmt_end() -> Sym {
    alt(vec![seq(vec![opt(lit(",")), t(Terminal::Newline)]), lit(";")])
}

fn production(
    group: &'static str,
    name: &'static str,
    gate: DialectGate,
    rhs: Sym,
    note: &'static str,
) -> Production {
    Production {
        group,
        name,
        gate,
        rhs,
        note,
    }
}

// ---------------------------------------------------------------------------------------------
// The grammar table.
// ---------------------------------------------------------------------------------------------

/// Builds the complete formal grammar table.
pub fn build_grammar() -> Grammar {
    use DialectGate::{Both, Compat, Native};
    let mut p: Vec<Production> = Vec::new();
    let mut add = |group, name, gate, rhs, note| {
        p.push(production(group, name, gate, rhs, note));
    };

    // ---- Module structure ----
    add(
        "Module structure",
        "program",
        Both,
        seq(vec![
            star(t(Terminal::Newline)),
            star(n("top_level")),
            t(Terminal::Eof),
        ]),
        "",
    );
    add(
        "Module structure",
        "top_level",
        Both,
        alt(vec![n("top_decl"), n("top_stmt")]),
        "",
    );
    add(
        "Module structure",
        "top_decl",
        Both,
        alt(vec![
            n("struct_decl"),
            n("enum_decl"),
            n("import_decl"),
            n("extern_decl"),
            n("func_decl"),
            n("pub_const_decl"),
        ]),
        "",
    );
    add(
        "Module structure",
        "top_stmt",
        Both,
        n("stmt"),
        "",
    );
    add(
        "Module structure",
        "line_end",
        Both,
        line_end(),
        "",
    );
    add(
        "Module structure",
        "stmt_end_tuple",
        Both,
        tuple_stmt_end(),
        "",
    );
    add(
        "Module structure",
        "pub_const_decl",
        Both,
        seq(vec![
            lit("pub"),
            id(),
            opt(seq(vec![lit(":"), n("type")])),
            lit("="),
            n("simple_literal"),
            n("line_end"),
        ]),
        "",
    );
    add(
        "Module structure",
        "simple_literal",
        Both,
        alt(vec![
            t(Terminal::Int),
            t(Terminal::Float),
            t(Terminal::True),
            t(Terminal::False),
            t(Terminal::String),
            t(Terminal::None),
        ]),
        "",
    );

    // ---- Imports ----
    add(
        "Imports",
        "import_decl",
        Both,
        alt(vec![
            seq(vec![
                lit("import"),
                n("dotted_path"),
                opt(seq(vec![lit("as"), n("import_name")])),
                n("line_end"),
            ]),
            seq(vec![
                lit("from"),
                n("dotted_path"),
                lit("import"),
                n("import_name"),
                star(seq(vec![lit(","), n("import_name")])),
                n("line_end"),
            ]),
        ]),
        "",
    );
    add(
        "Imports",
        "dotted_path",
        Both,
        seq(vec![id(), star(seq(vec![lit("."), id()]))]),
        "",
    );
    add(
        "Imports",
        "import_name",
        Both,
        seq(vec![id(), opt(seq(vec![lit("as"), id()]))]),
        "",
    );

    // ---- Classes and enums ----
    add(
        "Classes and enums",
        "struct_decl",
        Both,
        seq(vec![
            opt(lit("pub")),
            alt(vec![lit("class"), lit("struct")]),
            id(),
            opt(n("type_params")),
            opt(seq(vec![
                lit("("),
                opt(rep_opt_trailing(id(), ",")),
                lit(")"),
            ])),
            lit(":"),
            t(Terminal::Newline),
            t(Terminal::Indent),
            star(t(Terminal::Newline)),
            n("struct_member"),
            star(seq(vec![star(t(Terminal::Newline)), n("struct_member")])),
            star(t(Terminal::Newline)),
            t(Terminal::Dedent),
        ]),
        "",
    );
    add(
        "Classes and enums",
        "struct_member",
        Both,
        alt(vec![
            seq(vec![lit("pass"), n("line_end")]),
            n("field_decl"),
            n("method_decl"),
        ]),
        "",
    );
    add(
        "Classes and enums",
        "field_decl",
        Both,
        seq(vec![id(), lit(":"), n("type"), n("line_end")]),
        "",
    );
    add(
        "Classes and enums",
        "method_decl",
        Both,
        seq(vec![
            opt(n("decorators")),
            alt(vec![lit("def"), lit("func")]),
            id(),
            opt(n("type_params")),
            lit("("),
            n("method_params"),
            lit(")"),
            opt(seq(vec![lit("->"), n("type")])),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "",
    );
    add(
        "Classes and enums",
        "method_params",
        Both,
        seq(vec![
            lit("self"),
            opt(seq(vec![lit(":"), n("type")])),
            opt(seq(vec![lit(","), n("param_list")])),
        ]),
        "",
    );
    add(
        "Classes and enums",
        "enum_decl",
        Both,
        seq(vec![
            opt(lit("pub")),
            lit("enum"),
            id(),
            lit(":"),
            t(Terminal::Newline),
            t(Terminal::Indent),
            star(t(Terminal::Newline)),
            star(seq(vec![star(t(Terminal::Newline)), n("enum_member")])),
            n("enum_variant"),
            star(seq(vec![star(t(Terminal::Newline)), n("enum_member")])),
            star(t(Terminal::Newline)),
            t(Terminal::Dedent),
        ]),
        "",
    );
    add(
        "Classes and enums",
        "enum_member",
        Both,
        alt(vec![
            seq(vec![lit("pass"), n("line_end")]),
            n("enum_variant"),
        ]),
        "",
    );
    add(
        "Classes and enums",
        "enum_variant",
        Both,
        seq(vec![
            id(),
            opt(seq(vec![
                lit("("),
                opt(rep_opt_trailing(n("enum_field"), ",")),
                lit(")"),
            ])),
            n("line_end"),
        ]),
        "",
    );
    add(
        "Classes and enums",
        "enum_field",
        Both,
        seq(vec![opt(seq(vec![id(), lit(":")])), n("type")]),
        "",
    );

    // ---- Functions, decorators and externs ----
    add(
        "Functions and externs",
        "func_decl",
        Both,
        seq(vec![
            opt(n("decorators")),
            alt(vec![
                seq(vec![
                    opt(lit("pub")),
                    lit("fn"),
                    id(),
                    opt(n("type_params")),
                    lit("("),
                    n("param_list"),
                    lit(")"),
                    opt(seq(vec![lit("->"), n("type")])),
                    lit(":"),
                    t(Terminal::Newline),
                    n("block"),
                ]),
                seq(vec![
                    alt(vec![lit("def"), lit("func")]),
                    id(),
                    opt(n("type_params")),
                    lit("("),
                    n("param_list"),
                    lit(")"),
                    opt(seq(vec![lit("->"), n("type")])),
                    lit(":"),
                    t(Terminal::Newline),
                    n("block"),
                ]),
            ]),
        ]),
        "",
    );
    add(
        "Functions and externs",
        "param",
        Both,
        seq(vec![
            id(),
            opt(seq(vec![lit(":"), n("type")])),
            opt(seq(vec![lit("="), n("expr")])),
        ]),
        "",
    );
    add(
        "Functions and externs",
        "param_list",
        Both,
        opt(rep_opt_trailing(n("param_item"), ",")),
        "",
    );
    add(
        "Functions and externs",
        "param_item",
        Both,
        alt(vec![
            seq(vec![
                lit("**"),
                id(),
                opt(seq(vec![lit(":"), n("type")])),
            ]),
            seq(vec![
                lit("*"),
                id(),
                opt(seq(vec![lit(":"), n("type")])),
            ]),
            lit("*"),
            n("param"),
        ]),
        "",
    );
    add(
        "Functions and externs",
        "type_params",
        Both,
        seq(vec![
            lit("["),
            rep_opt_trailing(n("type_param"), ","),
            lit("]"),
        ]),
        "",
    );
    add(
        "Functions and externs",
        "type_param",
        Both,
        seq(vec![
            id(),
            opt(seq(vec![lit(":"), n("type_bound")])),
        ]),
        "",
    );
    add(
        "Functions and externs",
        "type_bound",
        Both,
        alt(vec![
            n("type"),
            seq(vec![
                lit("("),
                opt(rep_opt_trailing(n("type"), ",")),
                lit(")"),
            ]),
        ]),
        "",
    );
    add(
        "Functions and externs",
        "decorators",
        Both,
        nonempty(n("decorator")),
        "",
    );
    add(
        "Functions and externs",
        "decorator",
        Both,
        alt(vec![n("unsafe_decorator"), n("safety_opt_out_decorator")]),
        "",
    );
    add(
        "Functions and externs",
        "unsafe_decorator",
        Both,
        seq(vec![
            lit("@"),
            lit("archx"),
            lit("."),
            lit("unsafe"),
            lit("("),
            t(Terminal::String),
            lit(")"),
            n("line_end"),
        ]),
        "",
    );
    add(
        "Functions and externs",
        "safety_opt_out_decorator",
        Native,
        seq(vec![
            lit("@"),
            lit("archx"),
            lit("."),
            alt(vec![
                seq(vec![lit("boundscheck"), lit("("), t(Terminal::False), lit(")")]),
                seq(vec![
                    lit("negative_index"),
                    lit("("),
                    t(Terminal::False),
                    lit(")"),
                ]),
                seq(vec![lit("overflow"), lit("("), lit("assume"), lit(")")]),
            ]),
            n("line_end"),
        ]),
        "`@archx.boundscheck(False)`, `@archx.negative_index(False)`, `@archx.overflow(assume)` are rejected in compat with E0802.",
    );
    add(
        "Functions and externs",
        "extern_decl",
        Native,
        seq(vec![
            n("decorators"),
            lit("extern"),
            t(Terminal::String),
            lit("fn"),
            id(),
            lit("("),
            opt(rep_opt_trailing(n("extern_param"), ",")),
            lit(")"),
            opt(seq(vec![lit("->"), n("type")])),
            alt(vec![t(Terminal::Newline), lit(";"), t(Terminal::Eof)]),
        ]),
        "Bodyless `extern \"C\" fn` declarations are rejected in compat with E0802.",
    );
    add(
        "Functions and externs",
        "extern_param",
        Native,
        seq(vec![
            id(),
            lit(":"),
            n("type"),
            opt(seq(vec![lit("@"), alt(vec![lit("owned"), lit("borrowed")])])),
        ]),
        "`extern \"C\"` declarations (and therefore their parameters) are native-only.",
    );

    // ---- Statements ----
    add(
        "Statements",
        "block",
        Both,
        seq(vec![
            t(Terminal::Indent),
            star(t(Terminal::Newline)),
            n("stmt"),
            star(seq(vec![star(t(Terminal::Newline)), n("stmt")])),
            star(t(Terminal::Newline)),
            t(Terminal::Dedent),
        ]),
        "",
    );
    add(
        "Statements",
        "stmt",
        Both,
        alt(vec![
            n("pass_stmt"),
            n("assert_stmt"),
            n("raise_stmt"),
            n("try_stmt"),
            n("global_stmt"),
            n("del_stmt"),
            n("local_func_stmt"),
            n("let_stmt"),
            n("annotated_assign"),
            n("return_stmt"),
            n("match_stmt"),
            n("if_stmt"),
            n("while_stmt"),
            n("for_stmt"),
            n("region_stmt"),
            n("break_stmt"),
            n("continue_stmt"),
            n("assignment_stmt"),
            n("expr_stmt"),
        ]),
        "",
    );
    add(
        "Statements",
        "pass_stmt",
        Both,
        seq(vec![lit("pass"), n("line_end")]),
        "",
    );
    add(
        "Statements",
        "break_stmt",
        Both,
        seq(vec![lit("break"), n("line_end")]),
        "",
    );
    add(
        "Statements",
        "continue_stmt",
        Both,
        seq(vec![lit("continue"), n("line_end")]),
        "",
    );
    add(
        "Statements",
        "local_func_stmt",
        Both,
        seq(vec![
            alt(vec![lit("def"), lit("func"), lit("fn")]),
            id(),
            lit("("),
            n("param_list"),
            lit(")"),
            opt(seq(vec![lit("->"), n("type")])),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "",
    );
    add(
        "Statements",
        "assert_stmt",
        Both,
        seq(vec![
            lit("assert"),
            n("expr"),
            opt(seq(vec![lit(","), n("expr")])),
            n("line_end"),
        ]),
        "",
    );
    add(
        "Statements",
        "raise_stmt",
        Compat,
        seq(vec![lit("raise"), opt(n("expr")), n("line_end")]),
        "`raise` is a compat-dialect feature (native rejects it with E0801/E0802 guidance and uses `Result[T, E]`).",
    );
    add(
        "Statements",
        "global_stmt",
        Both,
        seq(vec![lit("global"), rep(id(), ","), n("line_end")]),
        "",
    );
    add(
        "Statements",
        "del_stmt",
        Both,
        seq(vec![
            lit("del"),
            id(),
            opt(seq(vec![lit("["), n("expr"), lit("]")])),
            n("line_end"),
        ]),
        "",
    );
    add(
        "Statements",
        "let_stmt",
        Both,
        alt(vec![
            seq(vec![
                lit("let"),
                lit("("),
                id(),
                lit(","),
                opt(rep_opt_trailing(id(), ",")),
                lit(")"),
                lit("="),
                tuple_expr(),
                n("stmt_end_tuple"),
            ]),
            seq(vec![
                lit("let"),
                id(),
                lit(","),
                opt(rep_opt_trailing(id(), ",")),
                lit("="),
                tuple_expr(),
                n("stmt_end_tuple"),
            ]),
            seq(vec![
                lit("let"),
                id(),
                opt(seq(vec![lit(":"), n("type")])),
                lit("="),
                tuple_expr(),
                n("stmt_end_tuple"),
            ]),
        ]),
        "",
    );
    add(
        "Statements",
        "annotated_assign",
        Both,
        seq(vec![
            id(),
            lit(":"),
            n("type"),
            lit("="),
            tuple_expr(),
            n("stmt_end_tuple"),
        ]),
        "",
    );
    add(
        "Statements",
        "return_stmt",
        Both,
        alt(vec![
            seq(vec![lit("return"), t(Terminal::Newline)]),
            seq(vec![lit("return"), t(Terminal::None), t(Terminal::Newline)]),
            seq(vec![lit("return"), tuple_expr(), n("stmt_end_tuple")]),
        ]),
        "",
    );
    add(
        "Statements",
        "if_stmt",
        Both,
        seq(vec![
            lit("if"),
            n("expr"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
            star(seq(vec![
                lit("elif"),
                n("expr"),
                lit(":"),
                t(Terminal::Newline),
                n("block"),
            ])),
            opt(seq(vec![
                lit("else"),
                lit(":"),
                t(Terminal::Newline),
                n("block"),
            ])),
        ]),
        "",
    );
    add(
        "Statements",
        "while_stmt",
        Both,
        seq(vec![
            lit("while"),
            n("expr"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
            opt(seq(vec![star(t(Terminal::Newline)), n("loop_else")])),
        ]),
        "",
    );
    add(
        "Statements",
        "loop_else",
        Both,
        seq(vec![
            lit("else"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "",
    );
    add(
        "Statements",
        "for_stmt",
        Both,
        alt(vec![
            n("for_range_stmt"),
            n("for_range_call_stmt"),
            n("for_each_stmt"),
            n("for_multi_stmt"),
        ]),
        "",
    );
    add(
        "Statements",
        "for_range_stmt",
        Both,
        seq(vec![
            lit("for"),
            n("single_loop_var"),
            lit("in"),
            n("expr"),
            lit(".."),
            n("expr"),
            opt(seq(vec![lit("step"), n("expr")])),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
            opt(seq(vec![star(t(Terminal::Newline)), n("loop_else")])),
        ]),
        "",
    );
    add(
        "Statements",
        "for_range_call_stmt",
        Both,
        seq(vec![
            lit("for"),
            n("single_loop_var"),
            lit("in"),
            n("range_call"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
            opt(seq(vec![star(t(Terminal::Newline)), n("loop_else")])),
        ]),
        "",
    );
    add(
        "Statements",
        "for_each_stmt",
        Both,
        seq(vec![
            lit("for"),
            n("single_loop_var"),
            lit("in"),
            n("expr"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
            opt(seq(vec![star(t(Terminal::Newline)), n("loop_else")])),
        ]),
        "",
    );
    add(
        "Statements",
        "for_multi_stmt",
        Both,
        seq(vec![
            lit("for"),
            n("multi_loop_vars"),
            lit("in"),
            n("expr"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "",
    );
    add(
        "Statements",
        "single_loop_var",
        Both,
        alt(vec![
            seq(vec![id(), opt(lit(","))]),
            seq(vec![lit("("), id(), opt(lit(",")), lit(")")]),
        ]),
        "",
    );
    add(
        "Statements",
        "multi_loop_vars",
        Both,
        alt(vec![
            seq(vec![
                id(),
                lit(","),
                rep_opt_trailing(id(), ","),
            ]),
            seq(vec![
                lit("("),
                id(),
                lit(","),
                rep_opt_trailing(id(), ","),
                lit(")"),
            ]),
        ]),
        "",
    );
    add(
        "Statements",
        "range_call",
        Both,
        alt(vec![
            seq(vec![
                lit("range"),
                lit("("),
                n("range_args"),
                lit(")"),
            ]),
            seq(vec![lit("("), n("range_call"), lit(")")]),
        ]),
        "",
    );
    add(
        "Statements",
        "range_args",
        Both,
        alt(vec![
            seq(vec![n("expr"), opt(lit(","))]),
            seq(vec![n("expr"), lit(","), n("expr"), opt(lit(","))]),
            seq(vec![
                n("expr"),
                lit(","),
                n("expr"),
                lit(","),
                n("expr"),
                opt(lit(",")),
            ]),
        ]),
        "",
    );
    add(
        "Statements",
        "region_stmt",
        Both,
        alt(vec![
            seq(vec![
                lit("region"),
                lit(":"),
                t(Terminal::Newline),
                n("block"),
            ]),
            seq(vec![
                lit("with"),
                lit("region"),
                lit(":"),
                t(Terminal::Newline),
                n("block"),
            ]),
        ]),
        "",
    );
    add(
        "Statements",
        "match_stmt",
        Both,
        seq(vec![
            lit("match"),
            tuple_expr(),
            opt(lit(",")),
            lit(":"),
            t(Terminal::Newline),
            t(Terminal::Indent),
            star(t(Terminal::Newline)),
            n("match_case"),
            star(seq(vec![star(t(Terminal::Newline)), n("match_case")])),
            star(t(Terminal::Newline)),
            t(Terminal::Dedent),
        ]),
        "",
    );
    add(
        "Statements",
        "match_case",
        Both,
        seq(vec![
            lit("case"),
            n("pattern"),
            opt(seq(vec![lit("if"), n("expr")])),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "",
    );
    add(
        "Statements",
        "try_stmt",
        Compat,
        seq(vec![
            lit("try"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
            n("try_tail"),
        ]),
        "`try`/`except`/`else`/`finally` is compat-only; native rejects it at parse time.",
    );
    add(
        "Statements",
        "try_tail",
        Compat,
        alt(vec![
            seq(vec![
                n("typed_except"),
                star(n("typed_except")),
                opt(n("bare_except")),
                opt(n("try_else")),
                opt(n("try_finally")),
            ]),
            seq(vec![
                n("bare_except"),
                opt(n("try_else")),
                opt(n("try_finally")),
            ]),
            n("try_finally"),
        ]),
        "The `except`/`else`/`finally` tail of `try` is compat-only with `try_stmt`.",
    );
    add(
        "Statements",
        "typed_except",
        Compat,
        seq(vec![
            lit("except"),
            n("except_types"),
            opt(seq(vec![lit("as"), id()])),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "`except <Type> [as name]` handler is compat-only.",
    );
    add(
        "Statements",
        "bare_except",
        Compat,
        seq(vec![
            lit("except"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "Bare `except:` handler is compat-only and must be the last handler.",
    );
    add(
        "Statements",
        "except_types",
        Compat,
        alt(vec![
            n("exception_name"),
            seq(vec![
                lit("("),
                n("exception_name"),
                star(seq(vec![lit(","), n("exception_name")])),
                opt(lit(",")),
                lit(")"),
            ]),
        ]),
        "Exception type or non-empty parenthesized tuple is compat-only.",
    );
    add(
        "Statements",
        "exception_name",
        Compat,
        alt(CLASSES.iter().map(|c| lit(c.name)).collect()),
        "Valid `except` names are the built-in exception classes from `src/exceptions.rs`; unknown names are E0503 and keywords are not identifiers.",
    );
    add(
        "Statements",
        "try_else",
        Compat,
        seq(vec![
            lit("else"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "`try ... else:` is compat-only and requires an `except` clause.",
    );
    add(
        "Statements",
        "try_finally",
        Compat,
        seq(vec![
            lit("finally"),
            lit(":"),
            t(Terminal::Newline),
            n("block"),
        ]),
        "`finally:` is compat-only; `try` requires at least one `except` or `finally`.",
    );
    add(
        "Statements",
        "assignment_stmt",
        Both,
        alt(vec![
            seq(vec![
                n("lvalue"),
                lit("="),
                tuple_expr(),
                n("stmt_end_tuple"),
            ]),
            seq(vec![n("lvalue"), n("aug_assign"), n("expr"), n("line_end")]),
            seq(vec![
                n("tuple_target"),
                lit("="),
                tuple_expr(),
                n("stmt_end_tuple"),
            ]),
            seq(vec![
                n("bare_tuple_target"),
                lit("="),
                tuple_expr(),
                n("stmt_end_tuple"),
            ]),
        ]),
        "",
    );
    add(
        "Statements",
        "aug_assign",
        Both,
        alt(vec![
            lit("+="),
            lit("-="),
            lit("*="),
            lit("**="),
            lit("/="),
            lit("//="),
            lit("%="),
        ]),
        "",
    );
    add(
        "Statements",
        "simple_var",
        Both,
        alt(vec![
            id(),
            seq(vec![lit("("), n("simple_var"), lit(")")]),
        ]),
        "",
    );
    add(
        "Statements",
        "tuple_target",
        Both,
        seq(vec![
            lit("("),
            n("simple_var"),
            lit(","),
            opt(rep_opt_trailing(n("simple_var"), ",")),
            lit(")"),
        ]),
        "",
    );
    add(
        "Statements",
        "bare_tuple_target",
        Both,
        seq(vec![
            n("simple_var"),
            lit(","),
            rep(id(), ","),
        ]),
        "",
    );
    add(
        "Statements",
        "lvalue",
        Both,
        alt(vec![
            seq(vec![
                lit("("),
                n("lvalue"),
                lit(")"),
                opt(n("lvalue_tail")),
            ]),
            seq(vec![n("simple_var"), opt(n("lvalue_tail"))]),
            seq(vec![n("postfix_primary"), n("lvalue_tail")]),
        ]),
        "",
    );
    add(
        "Statements",
        "lvalue_tail",
        Both,
        alt(vec![
            n("access_suffix"),
            seq(vec![n("postfix_suffix"), n("lvalue_tail")]),
        ]),
        "",
    );
    add(
        "Statements",
        "expr_stmt",
        Both,
        seq(vec![n("expr"), n("line_end")]),
        "",
    );

    // ---- Patterns ----
    add(
        "Patterns",
        "pattern",
        Both,
        n("or_pattern"),
        "",
    );
    add(
        "Patterns",
        "or_pattern",
        Both,
        seq(vec![n("single_pattern"), star(seq(vec![lit("|"), n("single_pattern")]))]),
        "",
    );
    add(
        "Patterns",
        "single_pattern",
        Both,
        alt(vec![
            t(Terminal::None),
            t(Terminal::True),
            t(Terminal::False),
            t(Terminal::Int),
            seq(vec![lit("-"), t(Terminal::Int)]),
            t(Terminal::Float),
            seq(vec![lit("-"), t(Terminal::Float)]),
            t(Terminal::String),
            seq(vec![lit("("), lit(")")]),
            seq(vec![lit("["), lit("]")]),
            seq(vec![lit("("), n("pattern"), lit(")")]),
            seq(vec![
                lit("("),
                n("pattern"),
                lit(","),
                opt(rep_opt_trailing(n("pattern"), ",")),
                lit(")"),
            ]),
            seq(vec![
                lit("["),
                rep_opt_trailing(n("pattern"), ","),
                lit("]"),
            ]),
            lit("_"),
            seq(vec![
                id(),
                lit("."),
                id(),
                opt(seq(vec![
                    lit("("),
                    opt(rep_opt_trailing(n("pattern"), ",")),
                    lit(")"),
                ])),
            ]),
            seq(vec![
                alt(vec![lit("Ok"), lit("Err")]),
                lit("("),
                opt(rep_opt_trailing(n("pattern"), ",")),
                lit(")"),
            ]),
            id(),
        ]),
        "",
    );

    // ---- Expressions ----
    add(
        "Expressions",
        "expr",
        Both,
        alt(vec![n("yield_expr"), n("lambda_expr"), n("conditional_expr")]),
        "",
    );
    add(
        "Expressions",
        "yield_expr",
        Both,
        alt(vec![
            seq(vec![lit("yield"), lit("from"), n("expr")]),
            seq(vec![lit("yield"), opt(n("expr"))]),
        ]),
        "",
    );
    add(
        "Expressions",
        "conditional_expr",
        Both,
        seq(vec![
            n("or_expr"),
            opt(seq(vec![lit("if"), n("or_expr"), lit("else"), n("expr")])),
        ]),
        "",
    );
    add(
        "Expressions",
        "lambda_expr",
        Both,
        alt(vec![
            seq(vec![
                lit("lambda"),
                n("lambda_paren_params"),
                opt(seq(vec![lit("->"), n("type")])),
                lit(":"),
                n("expr"),
            ]),
            seq(vec![
                lit("lambda"),
                opt(rep_opt_trailing(id(), ",")),
                lit(":"),
                n("expr"),
            ]),
        ]),
        "",
    );
    add(
        "Expressions",
        "lambda_paren_params",
        Both,
        seq(vec![
            lit("("),
            opt(rep_opt_trailing(
                seq(vec![id(), opt(seq(vec![lit(":"), n("type")]))]),
                ",",
            )),
            lit(")"),
        ]),
        "",
    );
    add(
        "Expressions",
        "or_expr",
        Both,
        seq(vec![n("and_expr"), star(seq(vec![lit("or"), n("and_expr")]))]),
        "",
    );
    add(
        "Expressions",
        "and_expr",
        Both,
        seq(vec![n("not_expr"), star(seq(vec![lit("and"), n("not_expr")]))]),
        "",
    );
    add(
        "Expressions",
        "not_expr",
        Both,
        alt(vec![
            seq(vec![lit("not"), n("not_expr")]),
            n("comparison"),
        ]),
        "",
    );
    add(
        "Expressions",
        "comparison",
        Both,
        seq(vec![n("bitor"), star(seq(vec![n("compare_op"), n("bitor")]))]),
        "",
    );
    add(
        "Expressions",
        "compare_op",
        Both,
        alt(vec![
            lit("=="),
            lit("!="),
            lit("<"),
            lit(">"),
            lit("<="),
            lit(">="),
            lit("in"),
            seq(vec![lit("not"), lit("in")]),
            lit("is"),
            seq(vec![lit("is"), lit("not")]),
        ]),
        "",
    );
    add(
        "Expressions",
        "bitor",
        Both,
        seq(vec![n("bitxor"), star(seq(vec![lit("|"), n("bitxor")]))]),
        "",
    );
    add(
        "Expressions",
        "bitxor",
        Both,
        seq(vec![n("bitand"), star(seq(vec![lit("^"), n("bitand")]))]),
        "",
    );
    add(
        "Expressions",
        "bitand",
        Both,
        seq(vec![n("shift"), star(seq(vec![lit("&"), n("shift")]))]),
        "",
    );
    add(
        "Expressions",
        "shift",
        Both,
        seq(vec![
            n("additive"),
            star(seq(vec![alt(vec![lit("<<"), lit(">>")]), n("additive")])),
        ]),
        "",
    );
    add(
        "Expressions",
        "additive",
        Both,
        seq(vec![
            n("multiplicative"),
            star(seq(vec![
                alt(vec![lit("+"), lit("-")]),
                n("multiplicative"),
            ])),
        ]),
        "",
    );
    add(
        "Expressions",
        "multiplicative",
        Both,
        seq(vec![
            n("unary"),
            star(seq(vec![
                alt(vec![lit("*"), lit("/"), lit("//"), lit("%")]),
                n("unary"),
            ])),
        ]),
        "",
    );
    add(
        "Expressions",
        "unary",
        Both,
        alt(vec![
            seq(vec![lit("-"), n("unary")]),
            seq(vec![lit("+"), n("unary")]),
            seq(vec![lit("~"), n("unary")]),
            n("power"),
        ]),
        "",
    );
    add(
        "Expressions",
        "power",
        Both,
        seq(vec![n("postfix_expr"), opt(seq(vec![lit("**"), n("unary")]))]),
        "",
    );
    add(
        "Expressions",
        "postfix_expr",
        Both,
        seq(vec![n("primary"), star(n("postfix_suffix"))]),
        "",
    );
    add(
        "Expressions",
        "postfix_suffix",
        Both,
        alt(vec![
            seq(vec![lit("["), n("slice_or_index"), lit("]")]),
            seq(vec![lit("."), id()]),
            seq(vec![
                lit("."),
                id(),
                lit("("),
                n("call_args"),
                lit(")"),
            ]),
            seq(vec![
                lit("("),
                n("call_expr_args"),
                lit(")"),
            ]),
            n("try_suffix"),
        ]),
        "",
    );
    add(
        "Expressions",
        "try_suffix",
        Native,
        lit("?"),
        "Postfix `?` (Result error propagation) is rejected in compat with E0802.",
    );
    add(
        "Expressions",
        "slice_or_index",
        Both,
        alt(vec![
            seq(vec![
                opt(n("expr")),
                lit(":"),
                opt(n("expr")),
                opt(seq(vec![lit(":"), opt(n("expr"))])),
            ]),
            n("expr"),
        ]),
        "",
    );
    add(
        "Expressions",
        "access_suffix",
        Both,
        alt(vec![
            seq(vec![lit("["), n("slice_or_index"), lit("]")]),
            seq(vec![lit("."), id()]),
        ]),
        "",
    );
    add(
        "Expressions",
        "primary",
        Both,
        alt(vec![
            t(Terminal::Int),
            n("bigint_literal"),
            t(Terminal::Float),
            t(Terminal::True),
            t(Terminal::False),
            t(Terminal::None),
            t(Terminal::String),
            t(Terminal::FString),
            n("named_expr"),
            n("list_display"),
            n("dict_or_set_display"),
            n("paren_expr"),
        ]),
        "",
    );
    add(
        "Expressions",
        "postfix_primary",
        Both,
        alt(vec![
            t(Terminal::Int),
            n("bigint_literal"),
            t(Terminal::Float),
            t(Terminal::True),
            t(Terminal::False),
            t(Terminal::None),
            t(Terminal::String),
            t(Terminal::FString),
            n("named_expr"),
            n("list_display"),
            n("dict_or_set_display"),
            n("paren_expr"),
        ]),
        "",
    );
    add(
        "Expressions",
        "bigint_literal",
        Compat,
        t(Terminal::BigInt),
        "Integer literals outside signed 64-bit range lex as BIGINT and are rejected in native (AX-027).",
    );
    add(
        "Expressions",
        "named_expr",
        Both,
        alt(vec![
            seq(vec![
                id(),
                opt(n("explicit_type_args")),
                lit("("),
                n("call_args"),
                lit(")"),
            ]),
            id(),
        ]),
        "",
    );
    add(
        "Expressions",
        "explicit_type_args",
        Both,
        seq(vec![
            lit("["),
            rep_opt_trailing(n("type"), ","),
            lit("]"),
        ]),
        "",
    );
    add(
        "Expressions",
        "call_expr_args",
        Both,
        opt(rep_opt_trailing(n("expr"), ",")),
        "",
    );
    add(
        "Expressions",
        "call_args",
        Both,
        opt(n("call_args_body")),
        "",
    );
    add(
        "Expressions",
        "call_args_body",
        Both,
        alt(vec![n("genexpr"), rep_opt_trailing(n("call_arg"), ",")]),
        "",
    );
    add(
        "Expressions",
        "call_arg",
        Both,
        alt(vec![
            seq(vec![lit("**"), n("expr")]),
            seq(vec![lit("*"), n("expr")]),
            n("kwarg"),
            n("expr"),
        ]),
        "",
    );
    add(
        "Expressions",
        "kwarg",
        Both,
        seq(vec![id(), lit("="), n("expr")]),
        "",
    );
    add(
        "Expressions",
        "list_display",
        Both,
        alt(vec![
            seq(vec![lit("["), lit("]")]),
            seq(vec![lit("["), n("expr"), n("comp_clauses"), lit("]")]),
            seq(vec![lit("["), n("expr"), lit(";"), n("expr"), lit("]")]),
            seq(vec![
                lit("["),
                rep_opt_trailing(n("expr"), ","),
                lit("]"),
            ]),
        ]),
        "",
    );
    add(
        "Expressions",
        "dict_or_set_display",
        Both,
        alt(vec![
            seq(vec![lit("{"), lit("}")]),
            seq(vec![
                lit("{"),
                n("expr"),
                lit(":"),
                n("expr"),
                n("comp_clauses"),
                lit("}"),
            ]),
            seq(vec![
                lit("{"),
                rep_opt_trailing(seq(vec![n("expr"), lit(":"), n("expr")]), ","),
                lit("}"),
            ]),
            seq(vec![lit("{"), n("expr"), n("comp_clauses"), lit("}")]),
            seq(vec![
                lit("{"),
                rep_opt_trailing(n("expr"), ","),
                lit("}"),
            ]),
        ]),
        "",
    );
    add(
        "Expressions",
        "paren_expr",
        Both,
        alt(vec![
            seq(vec![lit("("), lit(")")]),
            seq(vec![lit("("), n("expr"), n("comp_clauses"), lit(")")]),
            seq(vec![
                lit("("),
                n("expr"),
                lit(","),
                opt(rep_opt_trailing(n("expr"), ",")),
                lit(")"),
            ]),
            seq(vec![lit("("), n("expr"), lit(")")]),
        ]),
        "",
    );
    add(
        "Expressions",
        "genexpr",
        Both,
        seq(vec![n("expr"), n("comp_clauses")]),
        "",
    );
    add(
        "Expressions",
        "comp_clauses",
        Both,
        nonempty(n("comp_clause")),
        "",
    );
    add(
        "Expressions",
        "comp_clause",
        Both,
        seq(vec![
            lit("for"),
            n("comp_vars"),
            lit("in"),
            n("or_expr"),
            star(seq(vec![lit("if"), n("or_expr")])),
        ]),
        "",
    );
    add(
        "Expressions",
        "comp_vars",
        Both,
        alt(vec![
            seq(vec![
                lit("("),
                id(),
                star(seq(vec![lit(","), id()])),
                opt(lit(",")),
                lit(")"),
            ]),
            seq(vec![
                id(),
                star(seq(vec![lit(","), id()])),
                opt(lit(",")),
            ]),
        ]),
        "",
    );

    // ---- Types ----
    add("Types", "type", Both, n("type_union"), "");
    add(
        "Types",
        "type_union",
        Both,
        seq(vec![
            n("type_inner"),
            star(seq(vec![lit("|"), n("type_inner")])),
        ]),
        "",
    );
    add(
        "Types",
        "type_inner",
        Both,
        alt(vec![
            seq(vec![lit("("), lit(")")]),
            seq(vec![lit("("), n("type"), lit(")")]),
            seq(vec![
                lit("("),
                n("type"),
                lit(","),
                opt(rep_opt_trailing(n("type"), ",")),
                lit(")"),
            ]),
            seq(vec![lit("["), n("type"), lit("]")]),
            t(Terminal::None),
            seq(vec![
                lit("tuple"),
                opt(seq(vec![
                    lit("["),
                    opt(rep_opt_trailing(n("type"), ",")),
                    lit("]"),
                ])),
            ]),
            seq(vec![lit("Optional"), lit("["), n("type"), lit("]")]),
            seq(vec![lit("list"), opt(seq(vec![lit("["), n("type"), lit("]")]))]),
            seq(vec![
                lit("dict"),
                opt(seq(vec![lit("["), n("type"), lit(","), n("type"), lit("]")])),
            ]),
            seq(vec![lit("set"), opt(seq(vec![lit("["), n("type"), lit("]")]))]),
            lit("any"),
            lit("Any"),
            lit("int"),
            lit("i32"),
            lit("i64"),
            lit("float"),
            lit("bool"),
            lit("string"),
            lit("str"),
            lit("void"),
            n("result_type"),
            n("pointer_type"),
            seq(vec![lit("Fn"), lit("["), n("fn_params"), lit(","), n("type"), lit("]")]),
            seq(vec![
                lit("Callable"),
                opt(seq(vec![
                    lit("["),
                    n("callable_params"),
                    lit(","),
                    n("type"),
                    lit("]"),
                ])),
            ]),
            seq(vec![
                t(Terminal::TypeCtor),
                opt(seq(vec![
                    lit("["),
                    rep_opt_trailing(n("type"), ","),
                    lit("]"),
                ])),
            ]),
        ]),
        "",
    );
    add(
        "Types",
        "result_type",
        Native,
        seq(vec![
            lit("Result"),
            lit("["),
            n("type"),
            lit(","),
            n("type"),
            lit("]"),
        ]),
        "`Result[T, E]` is rejected in compat with E0802 (compat raises Python exceptions).",
    );
    add(
        "Types",
        "pointer_type",
        Native,
        alt(vec![lit("ptr"), lit("cstr")]),
        "`ptr` and `cstr` are rejected in compat with E0802.",
    );
    add(
        "Types",
        "fn_params",
        Both,
        alt(vec![
            seq(vec![
                lit("["),
                opt(rep_opt_trailing(n("type"), ",")),
                lit("]"),
            ]),
            seq(vec![
                lit("("),
                opt(rep_opt_trailing(n("type"), ",")),
                lit(")"),
            ]),
            n("type"),
        ]),
        "",
    );
    add(
        "Types",
        "callable_params",
        Both,
        alt(vec![
            seq(vec![
                lit("["),
                opt(rep_opt_trailing(n("type"), ",")),
                lit("]"),
            ]),
            n("type"),
        ]),
        "",
    );

    Grammar { productions: p }
}

// ---------------------------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------------------------

fn render_sym(sym: &Sym, parent_prec: u8) -> String {
    // Precedence: Choice 1, Sequence 2, Optional/Star 3, Atom 4.
    match sym {
        Sym::Nonterminal(name) => name.to_string(),
        Sym::Terminal(term) => term.render(),
        Sym::Choice(alts) => {
            let body = alts
                .iter()
                .map(|alt| render_sym(alt, 1))
                .collect::<Vec<_>>()
                .join(" | ");
            if parent_prec > 1 {
                format!("( {body} )")
            } else {
                body
            }
        }
        Sym::Sequence(items) => {
            if items.is_empty() {
                return "ε".to_string();
            }
            let body = items
                .iter()
                .map(|item| render_sym(item, 2))
                .collect::<Vec<_>>()
                .join(" ");
            if parent_prec > 2 {
                format!("( {body} )")
            } else {
                body
            }
        }
        Sym::Optional(inner) => format!("[ {} ]", render_sym(inner, 1)),
        Sym::Star(inner) => format!("{{ {} }}", render_sym(inner, 1)),
    }
}

const LEXICAL_GRAMMAR: &str = r#"All lexical tokens are produced identically in both dialects; dialect gating happens only in the
syntactic productions marked `[compat]` or `[native]` below.

Layout is indentation-sensitive, Python-style:
- Comments start with `#` outside a string/f-string and run to the end of the line.
- Blank and comment-only lines produce no tokens and do not affect the indentation stack.
- At the start of a non-blank logical line, leading spaces add 1 column and a tab advances to the
  next multiple of 4; an increase emits `INDENT`, a decrease emits one `DEDENT` per popped level.
  An unindent that does not match an active level is an error. Maximum block depth is 256.
- Newlines are `\n`, `\r\n` or `\r`, converted to `NEWLINE` outside `()`, `[]`, `{}`; inside any
  bracket pair newlines and indentation are ignored. Maximum bracket depth is 256.
- A final line without a newline is terminated before `EOF`; open blocks emit `DEDENT`s before `EOF`.
- Unicode letters are not identifier characters: identifiers are ASCII only.

```ebnf
(* Lexical grammar (character level); terminals in the syntactic grammar are named in CAPITALS. *)
digit          ::= "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
ident_start    ::= "A" .. "Z" | "a" .. "z" | "_" ;
ident_continue ::= ident_start | digit ;
IDENT          ::= ident_start { ident_continue } ;          (* soft keywords also lex as IDENT *)
TYPE_CTOR      ::= IDENT ;                                  (* any IDENT except the contextual type
                                                               spellings listed at the end *)

(* Numeric literals are decimal only (no 0x/0b/0o prefix, no leading sign). *)
digits         ::= digit { digit | "_" digit } ;            (* no leading/trailing/doubled "_" *)
INT            ::= digits ;                                 (* value fits signed 64-bit i64 *)
BIGINT         ::= digits ;                                 (* value does not fit i64 *)
FLOAT          ::= digits "." [ digits ] [ exponent ]
                 | digits exponent ;
exponent       ::= ( "e" | "E" ) [ "+" | "-" ] digits ;
                 (* "." is consumed as a decimal point only when not followed by "." or an
                    identifier-start character; `1..2` is INT ".." INT, `1.foo` is INT "." IDENT. *)

escape         ::= "\\" ( "n" | "t" | "r" | "\\" | "'" | '"' | "0" ) ;
STRING         ::= "'" { string_char | escape } "'"
                 | '"' { string_char | escape } '"'
                 | "'''" { triple_char | escape } "'''"
                 | '"""' { triple_char | escape } '"""' ;
                 (* single-quoted strings forbid raw newlines; triple-quoted strings allow them;
                    an unknown escape is a lexer error. *)

FSTRING        ::= ( "f" | "F" ) ( "'" | '"' ) { fstring_item } ( "'" | '"' ) ;
fstring_item   ::= fstring_char | "{{" | "}}" | "{" expr [ ":" format_spec ] "}" ;
                 (* no triple-quoted f-strings; `{...}` expressions may not contain a newline,
                    are lexed/parsed with the same expression grammar and dialect, and an empty
                    `{}` or a single `}` is rejected. `{{`/`}}` are literal braces. *)

TRUE           ::= "True" | "true" ;
FALSE          ::= "False" | "false" ;
NONE           ::= "None" ;
NEWLINE        ::= "\n" | "\r\n" | "\r" ;                    (* only outside brackets *)
INDENT         ::= <indentation increase> ;
DEDENT         ::= <indentation decrease> ;
EOF            ::= <end of source> ;

(* Hard keywords (reserved, never IDENT). *)
"def" | "func" | "fn" | "class" | "struct" | "region" | "with" | "pass" | "assert"
| "del" | "global" | "let" | "return" | "if" | "elif" | "else" | "while" | "for"
| "in" | "break" | "continue" | "try" | "except" | "finally" | "raise"
| "and" | "or" | "not" | "lambda"

(* Operators and punctuation, longest match first. *)
"->" | ".." | "**=" | "//=" | "**" | "//" | "<<" | ">>" | "==" | "!=" | "<=" | ">="
| "+=" | "-=" | "*=" | "/=" | "%="
| ":" | ";" | "|" | "." | "(" | ")" | "[" | "]" | "{" | "}" | "@" | "," | "+"
| "-" | "*" | "/" | "%" | "&" | "^" | "~" | "=" | "<" | ">" | "?"

(* Contextual identifiers: lexed as IDENT, matched by exact spelling where the grammar says so.
   They remain usable as ordinary variable/function names outside those grammar positions. *)
"pub" | "enum" | "import" | "from" | "as" | "is" | "step" | "match" | "case"
| "extern" | "archx" | "assume" | "owned" | "borrowed" | "_" | "Ok" | "Err" | "__name__"
| "self" | "range" | "unsafe" | "boundscheck" | "negative_index" | "overflow"
| "int" | "i32" | "i64" | "float" | "bool" | "str" | "string" | "void"
| "any" | "Any" | "list" | "dict" | "set" | "tuple" | "Optional" | "Result"
| "Fn" | "Callable" | "ptr" | "cstr"
```"#;

fn render_syntax(grammar: &Grammar) -> String {
    let mut out = String::from(
        "Notation (ISO-style EBNF): `|` alternation, juxtaposition concatenation, `[ x ]` optional,\n\
         `{ x }` zero-or-more, `( x )` grouping; quoted text is a literal token spelling, CAPITALS are\n\
         token classes from the lexical grammar, and `;` ends each production. Every production carries\n\
         a dialect annotation: `[both]`, `[compat]` or `[native]`. A gated production is unavailable\n\
         in the other dialect.\n\n```ebnf\n",
    );
    let mut current_group = "";
    for prod in &grammar.productions {
        if prod.group != current_group {
            if !current_group.is_empty() {
                out.push('\n');
            }
            out.push_str(&format!("(* {} *)\n", prod.group));
            current_group = prod.group;
        }
        out.push_str(&format!(
            "{} [{}] ::= {} ;\n",
            prod.name,
            prod.gate.tag(),
            render_sym(&prod.rhs, 0)
        ));
    }
    out.push_str("```\n");
    out
}

fn render_dialect_gates(grammar: &Grammar) -> String {
    let mut out = String::from(
        "Productions gated by dialect (the only grammar-level compat/native differences; semantic\n\
         divergences that do not change syntax are in `docs/DIALECTS.md`):\n\n\
         | Production | Dialect | Parser rule |\n|---|---|---|\n",
    );
    for prod in &grammar.productions {
        if prod.gate != DialectGate::Both {
            out.push_str(&format!(
                "| `{}` | `{}` | {} |\n",
                prod.name,
                prod.gate.tag(),
                prod.note
            ));
        }
    }
    out
}

/// Renders the canonical Markdown body of `docs/GRAMMAR.md` (without the tool's intro/footer).
pub fn render() -> String {
    let grammar = build_grammar();
    let mut out = String::new();
    out.push_str("## Lexical grammar\n\n");
    out.push_str(LEXICAL_GRAMMAR);
    out.push_str("\n\n## Syntactic grammar\n\n");
    out.push_str(&render_syntax(&grammar));
    out.push_str("\n## Dialect-gated productions\n\n");
    out.push_str(&render_dialect_gates(&grammar));
    out
}
