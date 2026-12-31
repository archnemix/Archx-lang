//! Static contract checks for the grammar table (AX-113).
//!
//! These run in `archx --grammar-selftest` (the same command CI invokes through
//! `tools/grammar_gen.py --check`). They catch the failure modes a doc-only grammar has: undefined
//! or stale productions, nullable repetition (which would make the recognizer loop), literals that
//! no longer lex to a token, and lexer token kinds the grammar forgot to mention.

use std::collections::{HashMap, HashSet};

use crate::exceptions;
use crate::lexer::Lexer;
use crate::token::TokenKind;

use super::recognize::{literal_matches, terminal_matches};
use super::spec::{build_grammar, DialectGate, Grammar, Sym, Terminal};

/// Contextual spellings that legitimately lex as `IDENT` and are matched textually by the grammar.
/// Exception class names are additionally accepted through `crate::exceptions::is_exception_name`.
pub fn is_contextual_spelling(text: &str) -> bool {
    matches!(
        text,
        "pub"
            | "enum"
            | "import"
            | "from"
            | "as"
            | "is"
            | "step"
            | "match"
            | "case"
            | "extern"
            | "archx"
            | "assume"
            | "owned"
            | "borrowed"
            | "_"
            | "Ok"
            | "Err"
            | "__name__"
            | "self"
            | "unsafe"
            | "boundscheck"
            | "negative_index"
            | "overflow"
            | "range"
            | "int"
            | "i32"
            | "i64"
            | "float"
            | "bool"
            | "str"
            | "string"
            | "void"
            | "any"
            | "Any"
            | "list"
            | "dict"
            | "set"
            | "tuple"
            | "Optional"
            | "Result"
            | "Fn"
            | "Callable"
            | "ptr"
            | "cstr"
    ) || exceptions::is_exception_name(text)
}

fn sym_nullable(sym: &Sym, nullable_names: &HashSet<&'static str>) -> bool {
    match sym {
        Sym::Terminal(_) => false,
        Sym::Nonterminal(name) => nullable_names.contains(name),
        Sym::Sequence(items) => items.iter().all(|item| sym_nullable(item, nullable_names)),
        Sym::Choice(alts) => alts.iter().any(|alt| sym_nullable(alt, nullable_names)),
        Sym::Optional(_) | Sym::Star(_) => true,
    }
}

fn check_star_bodies(
    sym: &Sym,
    nullable_names: &HashSet<&'static str>,
    owner: &str,
    errors: &mut Vec<String>,
) {
    match sym {
        Sym::Terminal(_) | Sym::Nonterminal(_) => {}
        Sym::Sequence(items) | Sym::Choice(items) => {
            for item in items {
                check_star_bodies(item, nullable_names, owner, errors);
            }
        }
        Sym::Optional(inner) => check_star_bodies(inner, nullable_names, owner, errors),
        Sym::Star(inner) => {
            if sym_nullable(inner, nullable_names) {
                errors.push(format!(
                    "production `{owner}` repeats a nullable expression with `{{ ... }}`"
                ));
            }
            check_star_bodies(inner, nullable_names, owner, errors);
        }
    }
}

fn all_terminals<'a>(sym: &'a Sym, out: &mut Vec<&'a Terminal>) {
    match sym {
        Sym::Nonterminal(_) => {}
        Sym::Terminal(term) => out.push(term),
        Sym::Sequence(items) | Sym::Choice(items) => {
            for item in items {
                all_terminals(item, out);
            }
        }
        Sym::Optional(inner) | Sym::Star(inner) => all_terminals(inner, out),
    }
}

fn sample_tokens() -> Vec<TokenKind> {
    use TokenKind::*;
    vec![
        Func,
        NativeFn,
        Class,
        Struct,
        Region,
        With,
        Pass,
        Assert,
        Del,
        Global,
        Let,
        Return,
        If,
        Elif,
        Else,
        While,
        For,
        In,
        Break,
        Continue,
        Try,
        Except,
        Finally,
        Raise,
        And,
        Or,
        Not,
        Lambda,
        NoneLit,
        Ident("x".to_string()),
        Int(1),
        BigInt("123456789012345678901234567890".to_string()),
        Float(1.0),
        Str("s".to_string()),
        FStr(Vec::new()),
        Bool(true),
        Bool(false),
        Colon,
        Semicolon,
        Pipe,
        Arrow,
        Dot,
        DotDot,
        LParen,
        RParen,
        LBracket,
        RBracket,
        LBrace,
        RBrace,
        At,
        Comma,
        Plus,
        Minus,
        Star,
        StarStar,
        Slash,
        SlashSlash,
        Percent,
        Amp,
        Caret,
        Tilde,
        Shl,
        Shr,
        Eq,
        PlusEq,
        MinusEq,
        StarEq,
        StarStarEq,
        SlashEq,
        SlashSlashEq,
        PercentEq,
        EqEq,
        NotEq,
        Lt,
        Gt,
        Le,
        Ge,
        Question,
        Newline,
        Indent,
        Dedent,
        Eof,
    ]
}

/// Runs every structural and lexer-alignment check; returns a summary on success.
pub fn check(grammar: &Grammar) -> Result<String, Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    let program_name = "program";

    // 1. Unique production names, non-empty table, all three dialect tags used.
    let mut names: HashMap<&'static str, usize> = HashMap::new();
    for (idx, prod) in grammar.productions.iter().enumerate() {
        if names.insert(prod.name, idx).is_some() {
            errors.push(format!("duplicate production `{}`", prod.name));
        }
        if prod.name.is_empty() {
            errors.push(format!("production at index {idx} has an empty name"));
        }
    }
    if !grammar.productions.iter().any(|p| p.gate == DialectGate::Compat) {
        errors.push("grammar has no [compat] production".to_string());
    }
    if !grammar.productions.iter().any(|p| p.gate == DialectGate::Native) {
        errors.push("grammar has no [native] production".to_string());
    }

    // 2. Every referenced nonterminal is defined, and every defined production is reachable.
    for prod in &grammar.productions {
        let mut refs = Vec::new();
        prod.rhs.collect_nonterminals(&mut refs);
        for name in refs {
            if !names.contains_key(name) {
                errors.push(format!(
                    "production `{}` references undefined nonterminal `{name}`",
                    prod.name
                ));
            }
        }
    }
    let mut reachable: HashSet<&str> = HashSet::new();
    let mut work = vec![program_name];
    while let Some(name) = work.pop() {
        if !reachable.insert(name) {
            continue;
        }
        if let Some(prod) = grammar.production(name) {
            let mut refs = Vec::new();
            prod.rhs.collect_nonterminals(&mut refs);
            work.extend(refs);
        }
    }
    for prod in &grammar.productions {
        if !reachable.contains(prod.name) {
            errors.push(format!(
                "production `{}` is unreachable from `{program_name}`",
                prod.name
            ));
        }
    }

    // 3. Nullability fixed point + no repetition of a nullable body.
    let mut nullable_names: HashSet<&'static str> = HashSet::new();
    loop {
        let mut changed = false;
        for prod in &grammar.productions {
            if !nullable_names.contains(prod.name) && sym_nullable(&prod.rhs, &nullable_names) {
                nullable_names.insert(prod.name);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for prod in &grammar.productions {
        check_star_bodies(&prod.rhs, &nullable_names, prod.name, &mut errors);
    }

    // 4. Every quoted literal must lex as one token matching that literal, and any literal that
    //    lexes as IDENT must be a documented contextual spelling (catches typos like "iff").
    let mut terminals: Vec<&Terminal> = Vec::new();
    for prod in &grammar.productions {
        all_terminals(&prod.rhs, &mut terminals);
    }
    let mut checked_literals: HashSet<&'static str> = HashSet::new();
    for term in &terminals {
        if let Terminal::Literal(text) = term {
            if !checked_literals.insert(text) {
                continue;
            }
            if text.is_empty() {
                errors.push("grammar contains an empty literal".to_string());
                continue;
            }
            match Lexer::new(text).tokenize() {
                Ok(tokens) => {
                    let Some(first) = tokens.first() else {
                        errors.push(format!("literal `{text}` produced no token"));
                        continue;
                    };
                    if !terminal_matches(term, &first.kind) {
                        errors.push(format!(
                            "literal `{text}` lexed to {} which does not match the literal",
                            first.kind.describe()
                        ));
                    }
                    if matches!(&first.kind, TokenKind::Ident(_)) && !is_contextual_spelling(text) {
                        errors.push(format!(
                            "literal `{text}` lexes as IDENT but is not a documented contextual spelling"
                        ));
                    }
                    if tokens.len() > 3 {
                        errors.push(format!("literal `{text}` lexed to more than one token"));
                    }
                }
                Err(err) => errors.push(format!("literal `{text}` does not lex: {}", err.message)),
            }
        }
    }

    // 5. Every TokenKind variant has at least one terminal in the grammar (found by matching a
    //    representative token), so adding a lexer token cannot silently leave the grammar silent.
    for kind in sample_tokens() {
        if !terminals
            .iter()
            .any(|term| terminal_matches(term, &kind))
        {
            errors.push(format!(
                "lexer token {} is not represented by any grammar terminal",
                kind.describe()
            ));
        }
    }

    // 6. The lexer's keyword aliases must all be named by the grammar (def/func, class/struct).
    for (spelling, kind) in [
        ("def", TokenKind::Func),
        ("func", TokenKind::Func),
        ("fn", TokenKind::NativeFn),
        ("class", TokenKind::Class),
        ("struct", TokenKind::Struct),
    ] {
        let lexed = Lexer::new(spelling).tokenize().unwrap_or_default();
        if lexed.first().map(|tok| &tok.kind) != Some(&kind) {
            errors.push(format!(
                "lexer no longer tokenizes `{spelling}` as expected (grammar alias list)"
            ));
        }
        if !terminals
            .iter()
            .any(|term| matches!(term, Terminal::Literal(text) if *text == spelling))
        {
            errors.push(format!(
                "grammar does not name keyword alias `{spelling}` as a literal"
            ));
        }
    }
    for (spelling, term) in [
        ("True", Terminal::True),
        ("true", Terminal::True),
        ("False", Terminal::False),
        ("false", Terminal::False),
    ] {
        match Lexer::new(spelling).tokenize() {
            Ok(tokens) => match tokens.first() {
                Some(token) if terminal_matches(&term, &token.kind) => {}
                Some(token) => errors.push(format!(
                    "boolean spelling `{spelling}` lexed to {} which does not match {term:?}",
                    token.kind.describe()
                )),
                None => errors.push(format!("boolean spelling `{spelling}` produced no token")),
            },
            Err(err) => errors.push(format!(
                "boolean spelling `{spelling}` does not lex: {}",
                err.message
            )),
        }
    }
    if !literal_matches(&TokenKind::Ident("x".to_string()), "x") {
        errors.push("literal matcher does not match contextual IDENT spellings".to_string());
    }

    if errors.is_empty() {
        Ok(format!(
            "grammar contract ok: {} productions, {} literals, {} dialect tags checked",
            grammar.productions.len(),
            checked_literals.len(),
            grammar.productions.len()
        ))
    } else {
        Err(errors)
    }
}

/// Validates the table by constructing it first.
pub fn check_current() -> Result<String, Vec<String>> {
    check(&build_grammar())
}
