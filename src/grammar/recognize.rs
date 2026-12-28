//! Generic EBNF recognizer over the compiler's real token stream.
//!
//! Every production is evaluated with memoized end-position sets (a small chart recognizer), which
//! keeps EBNF alternatives, optional suffixes and nested repetitions exact instead of relying on
//! PEG ordered-choice shortcuts. The input tokens always come from `crate::lexer::Lexer`, so the
//! validator cannot silently diverge from the lexer; `dialect` gates are checked on production entry.

use std::collections::{HashMap, HashSet};

use crate::dialect::Dialect;
use crate::token::{Token, TokenKind};

use super::spec::{Grammar, Sym, Terminal};

const MAX_RECURSION: usize = 1024;

/// Exact spelling match for a quoted grammar literal against a lexer token.
pub fn literal_matches(kind: &TokenKind, text: &str) -> bool {
    match kind {
        TokenKind::Func => text == "def" || text == "func",
        TokenKind::NativeFn => text == "fn",
        TokenKind::Class => text == "class",
        TokenKind::Struct => text == "struct",
        TokenKind::Region => text == "region",
        TokenKind::With => text == "with",
        TokenKind::Pass => text == "pass",
        TokenKind::Assert => text == "assert",
        TokenKind::Del => text == "del",
        TokenKind::Global => text == "global",
        TokenKind::Let => text == "let",
        TokenKind::Return => text == "return",
        TokenKind::If => text == "if",
        TokenKind::Elif => text == "elif",
        TokenKind::Else => text == "else",
        TokenKind::While => text == "while",
        TokenKind::For => text == "for",
        TokenKind::In => text == "in",
        TokenKind::Break => text == "break",
        TokenKind::Continue => text == "continue",
        TokenKind::Try => text == "try",
        TokenKind::Except => text == "except",
        TokenKind::Finally => text == "finally",
        TokenKind::Raise => text == "raise",
        TokenKind::Yield => text == "yield",
        TokenKind::And => text == "and",
        TokenKind::Or => text == "or",
        TokenKind::Not => text == "not",
        TokenKind::Lambda => text == "lambda",
        TokenKind::NoneLit => false,
        TokenKind::Ident(name) => name == text,
        TokenKind::Int(_) | TokenKind::BigInt(_) | TokenKind::Float(_) | TokenKind::Str(_) => false,
        TokenKind::FStr(_) | TokenKind::Bool(_) => false,
        TokenKind::Colon => text == ":",
        TokenKind::Semicolon => text == ";",
        TokenKind::Pipe => text == "|",
        TokenKind::Arrow => text == "->",
        TokenKind::Dot => text == ".",
        TokenKind::DotDot => text == "..",
        TokenKind::LParen => text == "(",
        TokenKind::RParen => text == ")",
        TokenKind::LBracket => text == "[",
        TokenKind::RBracket => text == "]",
        TokenKind::LBrace => text == "{",
        TokenKind::RBrace => text == "}",
        TokenKind::At => text == "@",
        TokenKind::Comma => text == ",",
        TokenKind::Plus => text == "+",
        TokenKind::Minus => text == "-",
        TokenKind::Star => text == "*",
        TokenKind::StarStar => text == "**",
        TokenKind::Slash => text == "/",
        TokenKind::SlashSlash => text == "//",
        TokenKind::Percent => text == "%",
        TokenKind::Amp => text == "&",
        TokenKind::Caret => text == "^",
        TokenKind::Tilde => text == "~",
        TokenKind::Shl => text == "<<",
        TokenKind::Shr => text == ">>",
        TokenKind::Eq => text == "=",
        TokenKind::PlusEq => text == "+=",
        TokenKind::MinusEq => text == "-=",
        TokenKind::StarEq => text == "*=",
        TokenKind::StarStarEq => text == "**=",
        TokenKind::SlashEq => text == "/=",
        TokenKind::SlashSlashEq => text == "//=",
        TokenKind::PercentEq => text == "%=",
        TokenKind::EqEq => text == "==",
        TokenKind::NotEq => text == "!=",
        TokenKind::Lt => text == "<",
        TokenKind::Gt => text == ">",
        TokenKind::Le => text == "<=",
        TokenKind::Ge => text == ">=",
        TokenKind::Question => text == "?",
        TokenKind::Newline => false,
        TokenKind::Indent => false,
        TokenKind::Dedent => false,
        TokenKind::Eof => false,
    }
}

/// Contextual type spellings that `src/parser/typ.rs` dispatches before the generic `Name[...]`
/// production. They are excluded from `TYPE_CTOR`.
pub fn is_reserved_type_name(name: &str) -> bool {
    matches!(
        name,
        "tuple"
            | "Optional"
            | "list"
            | "dict"
            | "set"
            | "any"
            | "Any"
            | "int"
            | "i32"
            | "i64"
            | "ptr"
            | "cstr"
            | "float"
            | "bool"
            | "string"
            | "str"
            | "void"
            | "Result"
            | "Fn"
            | "Callable"
    )
}

/// Whether `kind` satisfies a grammar terminal.
pub fn terminal_matches(term: &Terminal, kind: &TokenKind) -> bool {
    match term {
        Terminal::Ident => matches!(kind, TokenKind::Ident(_)),
        Terminal::Int => matches!(kind, TokenKind::Int(_)),
        Terminal::BigInt => matches!(kind, TokenKind::BigInt(_)),
        Terminal::Float => matches!(kind, TokenKind::Float(_)),
        Terminal::String => matches!(kind, TokenKind::Str(_)),
        Terminal::FString => matches!(kind, TokenKind::FStr(_)),
        Terminal::True => matches!(kind, TokenKind::Bool(true)),
        Terminal::False => matches!(kind, TokenKind::Bool(false)),
        Terminal::None => matches!(kind, TokenKind::NoneLit),
        Terminal::Newline => matches!(kind, TokenKind::Newline),
        Terminal::Indent => matches!(kind, TokenKind::Indent),
        Terminal::Dedent => matches!(kind, TokenKind::Dedent),
        Terminal::Eof => matches!(kind, TokenKind::Eof),
        Terminal::Literal(text) => literal_matches(kind, text),
        Terminal::TypeCtor => match kind {
            TokenKind::Ident(name) => !is_reserved_type_name(name),
            _ => false,
        },
    }
}

struct Ctx<'a> {
    grammar: &'a Grammar,
    tokens: &'a [Token],
    dialect: Dialect,
    index: HashMap<&'static str, usize>,
}

struct Cache {
    memo: HashMap<(usize, usize), Vec<usize>>,
    active: HashSet<(usize, usize)>,
}

fn normalize(mut positions: Vec<usize>) -> Vec<usize> {
    normalize_in_place(&mut positions);
    positions
}

fn normalize_in_place(positions: &mut Vec<usize>) {
    positions.sort_unstable();
    positions.dedup();
}

fn eval_prod(ctx: &Ctx<'_>, cache: &mut Cache, idx: usize, pos: usize, depth: usize) -> Vec<usize> {
    if depth > MAX_RECURSION {
        return Vec::new();
    }
    let prod = &ctx.grammar.productions[idx];
    if !prod.gate.allows(ctx.dialect) {
        return Vec::new();
    }
    let key = (idx, pos);
    if let Some(cached) = cache.memo.get(&key) {
        return cached.clone();
    }
    if !cache.active.insert(key) {
        return Vec::new();
    }
    let ends = eval_sym(ctx, cache, &prod.rhs, &[pos], depth + 1);
    cache.active.remove(&key);
    cache.memo.insert(key, ends.clone());
    ends
}

fn eval_sym(
    ctx: &Ctx<'_>,
    cache: &mut Cache,
    sym: &Sym,
    positions: &[usize],
    depth: usize,
) -> Vec<usize> {
    if positions.is_empty() || depth > MAX_RECURSION {
        return Vec::new();
    }
    match sym {
        Sym::Terminal(term) => {
            let mut out = Vec::new();
            for &pos in positions {
                if let Some(token) = ctx.tokens.get(pos) {
                    if terminal_matches(term, &token.kind) {
                        out.push(pos + 1);
                    }
                }
            }
            normalize(out)
        }
        Sym::Nonterminal(name) => {
            let Some(&idx) = ctx.index.get(name) else {
                return Vec::new();
            };
            let mut out = Vec::new();
            for &pos in positions {
                out.extend(eval_prod(ctx, cache, idx, pos, depth + 1));
            }
            normalize(out)
        }
        Sym::Sequence(items) => {
            let mut current = positions.to_vec();
            for item in items {
                current = eval_sym(ctx, cache, item, &current, depth + 1);
                if current.is_empty() {
                    break;
                }
            }
            current
        }
        Sym::Choice(alts) => {
            let mut out = Vec::new();
            for alt in alts {
                out.extend(eval_sym(ctx, cache, alt, positions, depth + 1));
            }
            normalize(out)
        }
        Sym::Optional(inner) => {
            let mut out = positions.to_vec();
            out.extend(eval_sym(ctx, cache, inner, positions, depth + 1));
            normalize(out)
        }
        Sym::Star(inner) => {
            let mut result = normalize(positions.to_vec());
            let mut frontier = result.clone();
            while !frontier.is_empty() {
                let mut next = eval_sym(ctx, cache, inner, &frontier, depth + 1);
                next.retain(|pos| result.binary_search(pos).is_err());
                if next.is_empty() {
                    break;
                }
                result.extend(next.iter().copied());
                normalize_in_place(&mut result);
                frontier = normalize(next);
            }
            result
        }
    }
}

/// Returns true when the grammar derives the complete token stream (ending after `EOF`).
pub fn accepts(grammar: &Grammar, tokens: &[Token], dialect: Dialect) -> bool {
    let mut index = HashMap::new();
    for (idx, prod) in grammar.productions.iter().enumerate() {
        index.insert(prod.name, idx);
    }
    let Some(&program) = index.get("program") else {
        return false;
    };
    let ctx = Ctx {
        grammar,
        tokens,
        dialect,
        index,
    };
    let mut cache = Cache {
        memo: HashMap::new(),
        active: HashSet::new(),
    };
    let ends = eval_prod(&ctx, &mut cache, program, 0, 0);
    ends.contains(&tokens.len())
}
