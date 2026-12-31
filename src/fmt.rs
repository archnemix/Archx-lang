//! AX-102: `archx fmt` — an idempotent, dialect-preserving, 4-space canonical formatter.
//!
//! Why a lossless token-stream formatter instead of an AST printer:
//! the parser's AST deliberately normalizes things a formatter must not change (`def`/`func`,
//! `class`/`struct`, `True`/`true`, quote styles, numeric spellings, f-string debug spacing) and
//! the lexer drops comments and blank lines. Printing an AST would therefore lose comments and can
//! alter observable semantics (notably `f"{x = }"` debug text) or dialect surface. Instead this
//! module scans source into raw lexemes + comments + physical lines, validates that the input and
//! the output both parse with the real lexer/parser, and rewrites only whitespace/indentation.
//! String and f-string tokens are emitted verbatim (a multiline triple-quoted string keeps every
//! byte between its quotes); line 1's dialect directive is kept byte-for-byte.
//!
//! The canonical style:
//! - 4 spaces per block indent level; tabs/spaces in leading indentation become canonical 4-space
//!   levels; bracket continuations use opener-indent + 4 (closing brackets align with the opener's
//!   line);
//! - one space around binary operators, after commas and normal colons, no space inside brackets;
//! - keyword arguments and unannotated defaults use tight `name=value`; annotated defaults
//!   (`x: T = v`) and assignments use spaced ` = `;
//! - slice colons are tight (`a[1:2]`, `a[::2]`), `..` is tight (`0..n`), unary operators bind
//!   tightly (`-1`, `*args`, `**kw`), inline comments are separated by two spaces;
//! - comments are preserved (text after `#` is unchanged except trailing whitespace), blank lines
//!   are preserved up to two consecutive lines, leading/trailing blank lines are dropped, and the
//!   file ends with one newline.

use std::collections::VecDeque;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::diag::{Diagnostic, Span};
use crate::dialect::{self, Dialect};
use crate::error_codes::Code;
use crate::{source_failure, DriverError, DriverResult};

// ---------------------------------------------------------------------------------------------
// Lossless scanner
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokKind {
    Word,
    Number,
    Str,
    Comment,
    Op,
}

#[derive(Debug, Clone)]
struct FmtTok {
    kind: TokKind,
    text: String,
}

#[derive(Debug, Clone)]
struct RawLine {
    /// Original leading indentation width, measured like the lexer (tab stops every 4 columns).
    orig_indent: usize,
    tokens: Vec<FmtTok>,
}

fn internal_error(message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        message: message.into(),
        span: Span::new(1, 1),
        code: Some(Code::InternalInvariant),
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Longest-match operator/punctuation scanner, mirroring `lexer.rs`'s token boundaries.
fn scan_operator(rest: &[u8]) -> Option<(&'static str, usize)> {
    let starts = |s: &[u8]| rest.len() >= s.len() && &rest[..s.len()] == s;
    if starts(b"**=") {
        return Some(("**=", 3));
    }
    if starts(b"//=") {
        return Some(("//=", 3));
    }
    for (text, len) in [
        ("**", 2),
        ("//", 2),
        ("<<", 2),
        (">>", 2),
        ("<=", 2),
        (">=", 2),
        ("==", 2),
        ("!=", 2),
        ("+=", 2),
        ("-=", 2),
        ("*=", 2),
        ("/=", 2),
        ("%=", 2),
        ("->", 2),
        ("..", 2),
    ] {
        if starts(text.as_bytes()) {
            return Some((text, len));
        }
    }
    let text = match rest.first()? {
        b'(' => "(",
        b')' => ")",
        b'[' => "[",
        b']' => "]",
        b'{' => "{",
        b'}' => "}",
        b',' => ",",
        b':' => ":",
        b';' => ";",
        b'@' => "@",
        b'.' => ".",
        b'+' => "+",
        b'-' => "-",
        b'*' => "*",
        b'/' => "/",
        b'%' => "%",
        b'=' => "=",
        b'<' => "<",
        b'>' => ">",
        b'&' => "&",
        b'|' => "|",
        b'^' => "^",
        b'~' => "~",
        b'?' => "?",
        _ => return None,
    };
    Some((text, 1))
}

fn scan_lines(source: &str) -> std::result::Result<Vec<RawLine>, Diagnostic> {
    let bytes = source.as_bytes();
    let mut pos = 0usize;
    let mut lines: Vec<RawLine> = Vec::new();
    let mut at_line_start = true;
    let mut orig_indent = 0usize;
    let mut line_tokens: Vec<FmtTok> = Vec::new();

    while pos < bytes.len() {
        if at_line_start {
            let mut col = 0usize;
            while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t') {
                if bytes[pos] == b' ' {
                    col += 1;
                } else {
                    col += 4 - (col % 4);
                }
                pos += 1;
            }
            match bytes.get(pos).copied() {
                None => break,
                Some(b'\n') => {
                    pos += 1;
                    lines.push(RawLine {
                        orig_indent: 0,
                        tokens: Vec::new(),
                    });
                    continue;
                }
                Some(b'\r') => {
                    pos += 1;
                    if bytes.get(pos) == Some(&b'\n') {
                        pos += 1;
                    }
                    lines.push(RawLine {
                        orig_indent: 0,
                        tokens: Vec::new(),
                    });
                    continue;
                }
                _ => {
                    orig_indent = col;
                    at_line_start = false;
                }
            }
        } else {
            while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t') {
                pos += 1;
            }
            if pos >= bytes.len() {
                break;
            }
        }

        let b = bytes[pos];
        if b == b'\n' || b == b'\r' {
            if b == b'\r' {
                pos += 1;
                if bytes.get(pos) == Some(&b'\n') {
                    pos += 1;
                }
            } else {
                pos += 1;
            }
            lines.push(RawLine {
                orig_indent,
                tokens: std::mem::take(&mut line_tokens),
            });
            at_line_start = true;
            orig_indent = 0;
            continue;
        }
        if b == b'#' {
            let start = pos;
            while pos < bytes.len() && bytes[pos] != b'\n' && bytes[pos] != b'\r' {
                pos += 1;
            }
            line_tokens.push(FmtTok {
                kind: TokKind::Comment,
                text: source[start..pos].to_string(),
            });
            continue;
        }
        if b == b'"' || b == b'\'' {
            let mut scan = crate::lexer::FStrRawScan::new(&bytes[pos..]);
            scan.skip_plain_string().map_err(|msg| {
                internal_error(format!("formatter scanner: {msg} near byte {pos}"))
            })?;
            let end = pos + scan.pos;
            line_tokens.push(FmtTok {
                kind: TokKind::Str,
                text: source[pos..end].to_string(),
            });
            pos = end;
            continue;
        }
        if (b == b'f' || b == b'F') && matches!(bytes.get(pos + 1), Some(b'"') | Some(b'\'')) {
            let mut scan = crate::lexer::FStrRawScan::new(&bytes[pos + 1..]);
            scan.skip_fstring_literal().map_err(|msg| {
                internal_error(format!("formatter scanner: {msg} near byte {pos}"))
            })?;
            let end = pos + 1 + scan.pos;
            line_tokens.push(FmtTok {
                kind: TokKind::Str,
                text: source[pos..end].to_string(),
            });
            pos = end;
            continue;
        }
        if b.is_ascii_digit() {
            let start = pos;
            while pos < bytes.len() && (bytes[pos].is_ascii_digit() || bytes[pos] == b'_') {
                pos += 1;
            }
            if pos < bytes.len()
                && bytes[pos] == b'.'
                && bytes.get(pos + 1) != Some(&b'.')
                && !matches!(bytes.get(pos + 1), Some(&c) if is_ident_start(c))
            {
                pos += 1;
                while pos < bytes.len() && (bytes[pos].is_ascii_digit() || bytes[pos] == b'_') {
                    pos += 1;
                }
            }
            if pos < bytes.len() && matches!(bytes[pos], b'e' | b'E') {
                pos += 1;
                if pos < bytes.len() && matches!(bytes[pos], b'+' | b'-') {
                    pos += 1;
                }
                while pos < bytes.len() && (bytes[pos].is_ascii_digit() || bytes[pos] == b'_') {
                    pos += 1;
                }
            }
            line_tokens.push(FmtTok {
                kind: TokKind::Number,
                text: source[start..pos].to_string(),
            });
            continue;
        }
        if is_ident_start(b) {
            let start = pos;
            while pos < bytes.len() && is_ident_continue(bytes[pos]) {
                pos += 1;
            }
            line_tokens.push(FmtTok {
                kind: TokKind::Word,
                text: source[start..pos].to_string(),
            });
            continue;
        }
        if let Some((text, len)) = scan_operator(&bytes[pos..]) {
            line_tokens.push(FmtTok {
                kind: TokKind::Op,
                text: text.to_string(),
            });
            pos += len;
            continue;
        }
        return Err(internal_error(format!(
            "formatter scanner: unexpected byte 0x{b:02x} near byte {pos}"
        )));
    }

    if !line_tokens.is_empty() {
        lines.push(RawLine {
            orig_indent,
            tokens: line_tokens,
        });
    }
    Ok(lines)
}

// ---------------------------------------------------------------------------------------------
// Layout (indentation) pass
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineKind {
    Blank,
    Comment,
    Code,
}

#[derive(Debug, Clone)]
struct LineLayout {
    kind: LineKind,
    orig_indent: usize,
    canonical_indent: usize,
    depth_before: usize,
}

fn update_indent_stack(stack: &mut Vec<usize>, orig: usize) {
    let top = *stack.last().unwrap();
    if orig > top {
        stack.push(orig);
    } else if orig < top {
        while stack.len() > 1 && *stack.last().unwrap() > orig {
            stack.pop();
        }
        if *stack.last().unwrap() < orig {
            // Only reachable for syntactically invalid input (the lexer rejects a mismatched
            // unindent); keep the mapping deterministic if a caller ever reaches it directly.
            stack.push(orig);
        }
    }
}

fn layout_lines(lines: &[RawLine]) -> Vec<LineLayout> {
    let mut out: Vec<LineLayout> = Vec::with_capacity(lines.len());
    let mut indent_stack = vec![0usize];
    // (closer, canonical indent of the line on which the opener appeared)
    let mut frames: Vec<(char, usize)> = Vec::new();

    for line in lines {
        let kind = if line.tokens.is_empty() {
            LineKind::Blank
        } else if line.tokens.len() == 1 && line.tokens[0].kind == TokKind::Comment {
            LineKind::Comment
        } else {
            LineKind::Code
        };
        let depth_before = frames.len();
        let mut canonical_indent = 0usize;

        match kind {
            LineKind::Blank => {}
            LineKind::Comment => {
                if depth_before > 0 {
                    canonical_indent = frames.last().unwrap().1 + 4;
                }
            }
            LineKind::Code => {
                if depth_before == 0 {
                    update_indent_stack(&mut indent_stack, line.orig_indent);
                    canonical_indent = (indent_stack.len() - 1) * 4;
                } else {
                    let opener_indent = frames.last().unwrap().1;
                    let starts_closing = line
                        .tokens
                        .first()
                        .map(|tok| matches!(tok.text.as_str(), ")" | "]" | "}"))
                        .unwrap_or(false);
                    canonical_indent = if starts_closing {
                        opener_indent
                    } else {
                        opener_indent + 4
                    };
                }
                for tok in &line.tokens {
                    match tok.text.as_str() {
                        "(" => frames.push((')', canonical_indent)),
                        "[" => frames.push((']', canonical_indent)),
                        "{" => frames.push(('}', canonical_indent)),
                        ")" | "]" | "}" => {
                            frames.pop();
                        }
                        _ => {}
                    }
                }
            }
        }

        out.push(LineLayout {
            kind,
            orig_indent: line.orig_indent,
            canonical_indent,
            depth_before,
        });
    }

    // Comment-only lines outside brackets: map their indentation onto the canonical block level.
    // Exact matches to an active block indent win; otherwise a comment in a fresh/deeper block takes
    // the next code line's level (comments between `if x:` and its body indent into that body), and
    // everything else snaps to the deepest enclosing level. Blank lines never carry indentation.
    let mut next_code: Vec<Option<usize>> = vec![None; lines.len()];
    let mut next = None;
    for i in (0..lines.len()).rev() {
        next_code[i] = next;
        if out[i].kind == LineKind::Code && out[i].depth_before == 0 {
            next = Some(i);
        }
    }
    let mut replay_stack = vec![0usize];
    for i in 0..lines.len() {
        if out[i].kind == LineKind::Code && out[i].depth_before == 0 {
            update_indent_stack(&mut replay_stack, out[i].orig_indent);
        } else if out[i].kind == LineKind::Comment && out[i].depth_before == 0 {
            let orig = out[i].orig_indent;
            let mut assigned = replay_stack
                .iter()
                .rposition(|&width| width == orig)
                .map(|level| level * 4);
            if assigned.is_none() {
                if let Some(j) = next_code[i] {
                    let top = *replay_stack.last().unwrap();
                    if out[j].orig_indent >= top {
                        assigned = Some(out[j].canonical_indent);
                    }
                }
            }
            if assigned.is_none() {
                let level = replay_stack
                    .iter()
                    .rposition(|&width| width <= orig)
                    .unwrap_or(0);
                assigned = Some(level * 4);
            }
            out[i].canonical_indent = assigned.unwrap_or(0);
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Token spacing and state
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default)]
struct TokenFlags {
    is_word: bool,
    is_atom: bool,
    is_open: bool,
    is_close: bool,
    is_comma_semi: bool,
    is_dot: bool,
    is_colon: bool,
    colon_slice: bool,
    colon_lambda: bool,
    is_dotdot: bool,
    is_prefix_at: bool,
    is_question: bool,
    is_unary: bool,
    is_binary_op: bool,
    is_tight_eq: bool,
    is_lambda_word: bool,
    open_is_type_params: bool,
    word_needs_open_space: bool,
    expr_end: bool,
}

struct BracketFrame {
    opener: char,
    is_type_params: bool,
    has_colon_since_comma: bool,
}

struct FormatState {
    brackets: Vec<BracketFrame>,
    lambda_depths: Vec<usize>,
    prev_expr_end: bool,
    history: VecDeque<(bool, String)>,
    /// Inside a top-level `for ... in ...` header: lets the contextual `step` keyword be
    /// recognized as a keyword there while a variable named `step` elsewhere stays an identifier.
    in_for_header: bool,
    saw_dotdot: bool,
}

impl FormatState {
    fn new() -> Self {
        Self {
            brackets: Vec::new(),
            lambda_depths: Vec::new(),
            prev_expr_end: false,
            history: VecDeque::new(),
            in_for_header: false,
            saw_dotdot: false,
        }
    }

    fn end_line(&mut self) {
        // Outside brackets a newline terminates a statement; inside brackets newlines are ignored
        // by the grammar, so expression context (e.g. a leading binary operator on a continuation
        // line) carries across.
        if self.brackets.is_empty() {
            self.prev_expr_end = false;
            self.lambda_depths.clear();
            self.history.clear();
            self.in_for_header = false;
            self.saw_dotdot = false;
        }
    }
}

/// Hard keywords: reserved by the lexer, never identifiers, never end an expression.
fn is_hard_keyword_word(text: &str) -> bool {
    matches!(
        text,
        "def"
            | "func"
            | "fn"
            | "class"
            | "struct"
            | "region"
            | "with"
            | "pass"
            | "assert"
            | "del"
            | "global"
            | "let"
            | "return"
            | "if"
            | "elif"
            | "else"
            | "while"
            | "for"
            | "in"
            | "break"
            | "continue"
            | "try"
            | "except"
            | "finally"
            | "raise"
            | "and"
            | "or"
            | "not"
            | "lambda"
            | "match"
            | "case"
    )
}

/// Soft contextual words: the lexer emits them as identifiers (so e.g. `step * 73` in a loop body
/// is multiplication, not a leading unary `*`), but they still need a space before a following `(`.
fn is_soft_keyword_word(text: &str) -> bool {
    matches!(
        text,
        "pub" | "enum" | "import" | "from" | "as" | "is" | "step" | "extern" | "nonlocal"
    )
}

fn is_keyword_word(text: &str) -> bool {
    is_hard_keyword_word(text) || is_soft_keyword_word(text)
}

fn is_binary_operator(text: &str) -> bool {
    matches!(
        text,
        "/" | "//"
            | "%"
            | "=="
            | "!="
            | "<"
            | ">"
            | "<="
            | ">="
            | "+="
            | "-="
            | "*="
            | "/="
            | "//="
            | "%="
            | "**="
            | "|"
            | "&"
            | "^"
            | "<<"
            | ">>"
            | "->"
            | "="
            | "+"
            | "-"
            | "*"
            | "**"
    )
}

fn looks_like_type_params(history: &VecDeque<(bool, String)>) -> bool {
    if history.len() < 2 {
        return false;
    }
    let prev = &history[history.len() - 1];
    let prev2 = &history[history.len() - 2];
    prev.0
        && !is_keyword_word(&prev.1)
        && matches!(
            prev2.1.as_str(),
            "def" | "func" | "fn" | "class" | "struct" | "enum"
        )
}

fn classify_token(tok: &FmtTok, state: &FormatState) -> TokenFlags {
    let mut flags = TokenFlags::default();
    let text = tok.text.as_str();
    match tok.kind {
        TokKind::Word => {
            flags.is_word = true;
            let contextual_step = text == "step"
                && state.in_for_header
                && state.saw_dotdot
                && state.brackets.is_empty();
            let hard_keyword = is_hard_keyword_word(text) || contextual_step;
            flags.word_needs_open_space =
                hard_keyword || (is_soft_keyword_word(text) && !contextual_step);
            // Soft words lex as identifiers, so they can end an expression (`step * 73`).
            flags.expr_end = !hard_keyword;
            flags.is_lambda_word = text == "lambda";
        }
        TokKind::Number | TokKind::Str => {
            flags.is_atom = true;
            flags.expr_end = true;
        }
        TokKind::Op => match text {
            "(" | "[" | "{" => {
                flags.is_open = true;
                if text == "[" && looks_like_type_params(&state.history) {
                    flags.open_is_type_params = true;
                }
            }
            ")" | "]" | "}" => {
                flags.is_close = true;
                flags.expr_end = true;
            }
            "," | ";" => {
                flags.is_comma_semi = true;
            }
            ":" => {
                flags.is_colon = true;
                if state.lambda_depths.last() == Some(&state.brackets.len()) {
                    flags.colon_lambda = true;
                } else if let Some(frame) = state.brackets.last() {
                    if frame.opener == '[' && !frame.is_type_params {
                        flags.colon_slice = true;
                    }
                }
            }
            "." => {
                flags.is_dot = true;
            }
            ".." => {
                flags.is_dotdot = true;
            }
            "@" => {
                flags.is_prefix_at = true;
            }
            "?" => {
                flags.is_question = true;
                flags.expr_end = true;
            }
            "=" => {
                let tight = matches!(
                    state.brackets.last(),
                    Some(frame) if frame.opener == '(' && !frame.has_colon_since_comma
                );
                if tight {
                    flags.is_tight_eq = true;
                } else {
                    flags.is_binary_op = true;
                }
            }
            "~" => {
                flags.is_unary = true;
            }
            "+" | "-" | "*" | "**" => {
                if state.prev_expr_end {
                    flags.is_binary_op = true;
                } else {
                    flags.is_unary = true;
                }
            }
            _ if is_binary_operator(text) => {
                flags.is_binary_op = true;
            }
            _ => {}
        },
        TokKind::Comment => {}
    }
    flags
}

fn needs_space(pf: TokenFlags, cf: TokenFlags, cur_text: &str) -> bool {
    // Current token never takes a leading space.
    if matches!(
        cur_text,
        "," | ";" | ":" | ")" | "]" | "}" | "." | "?" | ".." | "@"
    ) {
        return false;
    }
    if cf.is_tight_eq {
        return false;
    }
    // Previous token suppresses a following space.
    if pf.is_open
        || pf.is_dot
        || pf.is_prefix_at
        || pf.is_dotdot
        || pf.is_unary
        || pf.is_tight_eq
    {
        return false;
    }
    if pf.is_colon {
        return !pf.colon_slice;
    }
    if pf.is_comma_semi || pf.is_binary_op {
        return true;
    }
    if pf.is_word {
        if cf.is_open {
            return pf.word_needs_open_space;
        }
        return true;
    }
    if pf.expr_end {
        if cf.is_open {
            return false;
        }
        return true;
    }
    true
}

/// True when removing the separator would merge two tokens into a different lexer token (or break
/// CPython tokenization for a numeric literal followed by attribute access, e.g. `1 .real`).
fn would_merge_tokens(prev: &FmtTok, cur: &FmtTok) -> bool {
    if prev.kind == TokKind::Number && cur.text == "." {
        return true;
    }
    if (prev.kind == TokKind::Word || prev.kind == TokKind::Number)
        && (cur.kind == TokKind::Word || cur.kind == TokKind::Number)
    {
        return true;
    }
    let a = prev.text.chars().last();
    let b = cur.text.chars().next();
    matches!(
        (a, b),
        (Some('*'), Some('*'))
            | (Some('/'), Some('/'))
            | (Some('/'), Some('='))
            | (Some('*'), Some('='))
            | (Some('<'), Some('<'))
            | (Some('<'), Some('='))
            | (Some('>'), Some('>'))
            | (Some('>'), Some('='))
            | (Some('='), Some('='))
            | (Some('!'), Some('='))
            | (Some('+'), Some('='))
            | (Some('-'), Some('='))
            | (Some('-'), Some('>'))
            | (Some('%'), Some('='))
            | (Some('.'), Some('.'))
    )
}

fn update_state(tok: &FmtTok, flags: TokenFlags, state: &mut FormatState) {
    if flags.is_lambda_word {
        state.lambda_depths.push(state.brackets.len());
    }
    match tok.text.as_str() {
        "(" => state.brackets.push(BracketFrame {
            opener: '(',
            is_type_params: false,
            has_colon_since_comma: false,
        }),
        "[" => state.brackets.push(BracketFrame {
            opener: '[',
            is_type_params: flags.open_is_type_params,
            has_colon_since_comma: false,
        }),
        "{" => state.brackets.push(BracketFrame {
            opener: '{',
            is_type_params: false,
            has_colon_since_comma: false,
        }),
        ")" | "]" | "}" => {
            state.brackets.pop();
        }
        "," | ";" => {
            if let Some(frame) = state.brackets.last_mut() {
                frame.has_colon_since_comma = false;
            }
        }
        ":" => {
            if flags.colon_lambda {
                state.lambda_depths.pop();
            } else if !flags.colon_slice {
                if let Some(frame) = state.brackets.last_mut() {
                    frame.has_colon_since_comma = true;
                }
            }
        }
        _ => {}
    }
    state.prev_expr_end = flags.expr_end;
    if flags.is_word && tok.text == "for" && state.brackets.is_empty() {
        state.in_for_header = true;
        state.saw_dotdot = false;
    }
    if tok.text == ".." && state.in_for_header {
        state.saw_dotdot = true;
    }
    if tok.text == ":" && state.in_for_header && state.brackets.is_empty() {
        state.in_for_header = false;
        state.saw_dotdot = false;
    }
    state.history.push_back((flags.is_word, tok.text.clone()));
    while state.history.len() > 2 {
        state.history.pop_front();
    }
}

fn rstrip_ws(text: &str) -> &str {
    text.trim_end_matches([' ', '\t'])
}

fn format_code_line(tokens: &[FmtTok], state: &mut FormatState, out: &mut String) {
    let mut prev: Option<(&FmtTok, TokenFlags)> = None;
    for tok in tokens {
        if tok.kind == TokKind::Comment {
            // Inline comment: two spaces before `#`, comment text preserved.
            out.push_str("  ");
            out.push_str(rstrip_ws(&tok.text));
            break;
        }
        let cur_flags = classify_token(tok, state);
        if let Some((prev_tok, prev_flags)) = prev {
            let mut space = needs_space(prev_flags, cur_flags, &tok.text);
            if !space && would_merge_tokens(prev_tok, tok) {
                space = true;
            }
            if space {
                out.push(' ');
            }
        }
        out.push_str(&tok.text);
        update_state(tok, cur_flags, state);
        prev = Some((tok, cur_flags));
    }
}

fn render_lines(
    lines: &[RawLine],
    layout: &[LineLayout],
    marker_line: Option<&str>,
) -> std::result::Result<String, Diagnostic> {
    let mut output_lines: Vec<String> = Vec::new();
    let mut pending_blanks = 0usize;
    let mut started = false;
    let mut state = FormatState::new();

    for (i, line) in lines.iter().enumerate() {
        match layout[i].kind {
            LineKind::Blank => {
                if started {
                    pending_blanks = (pending_blanks + 1).min(2);
                }
            }
            LineKind::Comment => {
                if started {
                    for _ in 0..pending_blanks {
                        output_lines.push(String::new());
                    }
                }
                pending_blanks = 0;
                started = true;
                if i == 0 {
                    if let Some(marker) = marker_line {
                        output_lines.push(marker.to_string());
                        continue;
                    }
                }
                let indent = " ".repeat(layout[i].canonical_indent);
                output_lines.push(format!("{indent}{}", rstrip_ws(&line.tokens[0].text)));
            }
            LineKind::Code => {
                if started {
                    for _ in 0..pending_blanks {
                        output_lines.push(String::new());
                    }
                }
                pending_blanks = 0;
                started = true;
                let mut rendered = " ".repeat(layout[i].canonical_indent);
                format_code_line(&line.tokens, &mut state, &mut rendered);
                output_lines.push(rendered);
                state.end_line();
            }
        }
    }

    if output_lines.is_empty() {
        return Ok(String::new());
    }
    let mut out = output_lines.join("\n");
    out.push('\n');
    Ok(out)
}

fn validate_syntax(source: &str, dialect: Dialect) -> std::result::Result<(), Diagnostic> {
    let tokens = crate::lexer::Lexer::new(source).tokenize()?;
    let mut parser = crate::parser::Parser::new(tokens, dialect);
    parser.parse_program()?;
    Ok(())
}

/// Formats one source string. Validates the input under the declared (or overridden) dialect and
/// validates the formatted result before returning it; never rewrites tokens, strings, f-strings,
/// comments, or the dialect directive line.
pub(crate) fn format_source(
    source: &str,
    dialect_override: Option<Dialect>,
) -> std::result::Result<String, Diagnostic> {
    let declared = dialect::parse_directive(source)?;
    let dialect = dialect_override
        .or_else(|| declared.map(|spec| spec.dialect))
        .unwrap_or(Dialect::Compat);
    validate_syntax(source, dialect)?;

    let lines = scan_lines(source)?;
    let layout = layout_lines(&lines);
    let marker_line = if declared.is_some() {
        Some(
            source
                .split('\n')
                .next()
                .unwrap_or("")
                .trim_end_matches('\r')
                .to_string(),
        )
    } else {
        None
    };
    let formatted = render_lines(&lines, &layout, marker_line.as_deref())?;

    if formatted != source {
        validate_syntax(&formatted, dialect).map_err(|diag| {
            internal_error(format!(
                "formatted output failed syntax validation: {}",
                diag.message
            ))
        })?;
        if let Some(spec) = declared {
            match dialect::parse_directive(&formatted) {
                Ok(Some(out_spec))
                    if out_spec.dialect == spec.dialect && out_spec.version == spec.version => {}
                _ => {
                    return Err(internal_error(
                        "formatted output changed the dialect directive line",
                    ))
                }
            }
        }
    }
    Ok(formatted)
}

// ---------------------------------------------------------------------------------------------
// CLI: `archx fmt`
// ---------------------------------------------------------------------------------------------

fn fmt_help() {
    println!("usage: archx fmt [--check] [--dialect <compat|native>] [--stdout] [-o <file>] <path>...");
    println!("  format Archx source files in place with the canonical 4-space style");
    println!("  <path> may be a source file or a directory (searched recursively for Archx sources");
    println!("  and `.py` files carrying an `# archx:` directive); no path means `.`");
    println!("  --check          report files that would change and exit 1, without modifying them");
    println!("  --stdout         write the formatted source to stdout instead of rewriting files");
    println!("  -o, --output <file>  write one formatted input to <file>");
    println!("  --dialect <compat|native>  validate syntax under this dialect (directive unchanged)");
    println!("  `-` as the only path reads stdin and writes formatted source to stdout");
}

struct FmtOptions {
    check: bool,
    stdout: bool,
    output: Option<PathBuf>,
    dialect: Option<Dialect>,
    inputs: Vec<PathBuf>,
    stdin: bool,
}

fn parse_fmt_args(args: &[String]) -> DriverResult<Option<FmtOptions>> {
    let mut options = FmtOptions {
        check: false,
        stdout: false,
        output: None,
        dialect: None,
        inputs: Vec::new(),
        stdin: false,
    };
    let mut i = 0usize;
    let mut literal_paths = false;
    while i < args.len() {
        let arg = args[i].as_str();
        if literal_paths {
            push_fmt_input(&mut options, arg)?;
            i += 1;
            continue;
        }
        match arg {
            "-h" | "--help" => {
                fmt_help();
                return Ok(None);
            }
            "--" => {
                literal_paths = true;
            }
            "--check" => options.check = true,
            "--stdout" => options.stdout = true,
            "-o" | "--output" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(Code::MissingOptionValue, "missing value after `--output`")
                })?;
                options.output = Some(PathBuf::from(value));
            }
            other if other.starts_with("--output=") => {
                options.output = Some(PathBuf::from(&other["--output=".len()..]));
            }
            "--dialect" => {
                i += 1;
                let value = args.get(i).ok_or_else(|| {
                    DriverError::new(Code::MissingOptionValue, "missing value after `--dialect`")
                })?;
                options.dialect = Some(parse_fmt_dialect(value)?);
            }
            other if other.starts_with("--dialect=") => {
                options.dialect = Some(parse_fmt_dialect(&other["--dialect=".len()..])?);
            }
            "-" => push_fmt_input(&mut options, "-")?,
            other if other.starts_with('-') => {
                return Err(DriverError::new(
                    Code::UnknownOption,
                    format!("unknown option `{other}` for `fmt` (try `archx fmt --help`)"),
                ));
            }
            path => push_fmt_input(&mut options, path)?,
        }
        i += 1;
    }
    Ok(Some(options))
}

fn parse_fmt_dialect(value: &str) -> DriverResult<Dialect> {
    Dialect::parse(value).ok_or_else(|| {
        DriverError::new(
            Code::UnknownOption,
            format!("unknown dialect `{value}` (expected `compat` or `native`)"),
        )
    })
}

fn push_fmt_input(options: &mut FmtOptions, arg: &str) -> DriverResult<()> {
    if arg == "-" {
        if options.stdin {
            return Err(DriverError::new(
                Code::MultipleInputs,
                "`archx fmt` can read stdin (`-`) only once",
            ));
        }
        options.stdin = true;
        return Ok(());
    }
    options.inputs.push(PathBuf::from(arg));
    Ok(())
}

fn has_archx_directive_line(source: &str) -> bool {
    let first = source.lines().next().unwrap_or("");
    let trimmed = first.trim_start();
    if !trimmed.starts_with('#') {
        return false;
    }
    trimmed[1..].trim_start().starts_with("archx:")
}

fn collect_directory_files(dir: &Path, out: &mut Vec<PathBuf>) -> DriverResult<()> {
    let read = fs::read_dir(dir).map_err(|error| {
        DriverError::new(
            Code::UnreadableInput,
            format!("cannot read directory `{}`: {error}", dir.display()),
        )
    })?;
    let mut entries: Vec<PathBuf> = read
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for entry in entries {
        let meta = match fs::symlink_metadata(&entry) {
            Ok(meta) => meta,
            Err(error) => {
                return Err(DriverError::new(
                    Code::UnreadableInput,
                    format!("cannot inspect `{}`: {error}", entry.display()),
                ))
            }
        };
        let file_type = meta.file_type();
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
            // `integrator/` is the integrator AI's manual-test scratch folder: it holds
            // deliberately invalid lexer fixtures (unterminated strings, oversized literals)
            // that must never be readable as format drift (runs 52944352970/52946632084).
            if matches!(name, ".git" | "target" | ".archx-obj" | "integrator") {
                continue;
            }
            collect_directory_files(&entry, out)?;
        } else if file_type.is_file() {
            if crate::has_valid_archx_extension(&entry) {
                out.push(entry);
            } else if entry.extension().is_some_and(|ext| ext == "py") {
                let looks_archx = fs::read_to_string(&entry)
                    .map(|source| has_archx_directive_line(&source))
                    .unwrap_or(false);
                if looks_archx {
                    out.push(entry);
                }
            }
        }
    }
    Ok(())
}

fn collect_fmt_paths(options: &FmtOptions) -> DriverResult<Vec<PathBuf>> {
    let raw_inputs: Vec<PathBuf> = if options.inputs.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        options.inputs.clone()
    };
    let mut files: Vec<PathBuf> = Vec::new();
    for input in &raw_inputs {
        let meta = fs::symlink_metadata(input).map_err(|error| {
            DriverError::new(
                Code::UnreadableInput,
                format!("cannot read `{}`: {error}", input.display()),
            )
        })?;
        if meta.file_type().is_symlink() {
            let target_meta = fs::metadata(input).map_err(|error| {
                DriverError::new(
                    Code::UnreadableInput,
                    format!("cannot read `{}`: {error}", input.display()),
                )
            })?;
            if target_meta.is_dir() {
                collect_directory_files(input, &mut files)?;
            } else if target_meta.is_file() {
                files.push(input.clone());
            }
        } else if meta.is_dir() {
            collect_directory_files(input, &mut files)?;
        } else if meta.is_file() {
            files.push(input.clone());
        }
    }
    let mut unique: Vec<PathBuf> = Vec::new();
    for path in files {
        if !unique.contains(&path) {
            unique.push(path);
        }
    }
    if unique.is_empty() {
        return Err(DriverError::new(
            Code::MissingOptionValue,
            "`archx fmt` found no Archx source files to format",
        ));
    }
    Ok(unique)
}

fn fmt_read_source(path: &Path) -> DriverResult<String> {
    fs::read_to_string(path).map_err(|error| {
        DriverError::new(
            Code::UnreadableInput,
            format!("cannot read `{}`: {error}", path.display()),
        )
    })
}

fn fmt_write(path: &Path, contents: &str) -> DriverResult<()> {
    fs::write(path, contents).map_err(|error| {
        DriverError::new(
            Code::UnreadableInput,
            format!("cannot write `{}`: {error}", path.display()),
        )
    })
}

fn fmt_format_file(
    path: &Path,
    source: &str,
    options: &FmtOptions,
    json: bool,
) -> DriverResult<String> {
    format_source(source, options.dialect)
        .map_err(|diagnostic| source_failure(source, path, &diagnostic, json))
}

/// AX-102: `archx fmt` — lossless, idempotent, dialect-preserving formatter.
pub(crate) fn format_command(args: &[String], json: bool) -> DriverResult<i32> {
    let Some(options) = parse_fmt_args(args)? else {
        return Ok(0);
    };
    if options.check && (options.stdout || options.output.is_some()) {
        return Err(DriverError::new(
            Code::UnknownOption,
            "`archx fmt --check` cannot be combined with `--stdout` or `--output`",
        ));
    }
    if options.stdout && options.output.is_some() {
        return Err(DriverError::new(
            Code::UnknownOption,
            "`archx fmt --stdout` cannot be combined with `--output`",
        ));
    }
    if options.stdin && !options.inputs.is_empty() {
        return Err(DriverError::new(
            Code::MultipleInputs,
            "`archx fmt` takes either stdin (`-`) or file paths, not both",
        ));
    }

    if options.stdin {
        let mut source = String::new();
        std::io::stdin().read_to_string(&mut source).map_err(|error| {
            DriverError::new(
                Code::UnreadableInput,
                format!("cannot read stdin: {error}"),
            )
        })?;
        let formatted = fmt_format_file(Path::new("<stdin>"), &source, &options, json)?;
        if options.check {
            if formatted == source {
                return Ok(0);
            }
            println!("would reformat: <stdin>");
            return Ok(1);
        }
        match &options.output {
            Some(path) => fmt_write(path, &formatted)?,
            None => print!("{formatted}"),
        }
        return Ok(0);
    }

    let files = collect_fmt_paths(&options)?;
    if options.output.is_some() && files.len() != 1 {
        return Err(DriverError::new(
            Code::MultipleInputs,
            "`archx fmt --output` requires exactly one input file",
        ));
    }
    if options.stdout && files.len() != 1 {
        return Err(DriverError::new(
            Code::MultipleInputs,
            "`archx fmt --stdout` requires exactly one input file",
        ));
    }

    // Format (and validate) every input before mutating anything, so a syntax error in a later file
    // cannot leave earlier files half-formatted.
    let mut prepared: Vec<(PathBuf, String, String)> = Vec::with_capacity(files.len());
    for path in &files {
        let source = fmt_read_source(path)?;
        let formatted = fmt_format_file(path, &source, &options, json)?;
        prepared.push((path.clone(), source, formatted));
    }

    if options.check {
        let mut drifted = 0usize;
        for (path, source, formatted) in &prepared {
            if formatted != source {
                println!("would reformat: {}", path.display());
                drifted += 1;
            }
        }
        return Ok(if drifted == 0 { 0 } else { 1 });
    }
    if options.stdout {
        print!("{}", prepared[0].2);
        return Ok(0);
    }
    if let Some(output) = &options.output {
        fmt_write(output, &prepared[0].2)?;
        return Ok(0);
    }
    for (path, source, formatted) in &prepared {
        if formatted != source {
            fmt_write(path, formatted)?;
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt(source: &str) -> String {
        format_source(source, None).unwrap_or_else(|diag| panic!("format failed: {diag}"))
    }

    fn assert_idempotent(source: &str) {
        let once = fmt(source);
        let twice = fmt(&once);
        assert_eq!(once, twice, "fmt(fmt(x)) must equal fmt(x)");
    }

    #[test]
    fn canonical_spacing_and_four_space_indentation() {
        let source = r#"# archx: dialect=compat, version=1
def  greet( name:str,punct:str = "!",loud:bool=False)->str:
  msg=f"{name}{punct}"
  if loud and not False:
    return msg+'!'
  return msg
"#;
        let expected = r#"# archx: dialect=compat, version=1
def greet(name: str, punct: str = "!", loud: bool = False) -> str:
    msg = f"{name}{punct}"
    if loud and not False:
        return msg + '!'
    return msg
"#;
        assert_eq!(fmt(source), expected);
        assert_eq!(fmt(expected), expected);
    }

    #[test]
    fn comments_and_blank_lines_are_preserved_canonically() {
        let source = "# archx: dialect=native, version=1\n\n\n\n# top comment  \nlet x=1   # inline\n\n\n\nlet y = 2\n\n";
        let expected = "# archx: dialect=native, version=1\n\n\n# top comment\nlet x = 1  # inline\n\n\nlet y = 2\n";
        assert_eq!(fmt(source), expected);
        assert_idempotent(source);
    }

    #[test]
    fn comments_inside_blocks_reindent_with_their_block() {
        let source = "# archx: dialect=native, version=1\nfn f():\n  # inside\n   # deeper\n  let x=1\n  # trailing\n  return x\n";
        let expected = "# archx: dialect=native, version=1\nfn f():\n    # inside\n    # deeper\n    let x = 1\n    # trailing\n    return x\n";
        assert_eq!(fmt(source), expected);
        assert_idempotent(source);
    }

    #[test]
    fn multiline_strings_and_fstrings_are_verbatim() {
        let source = "# archx: dialect=compat, version=1\nx=f'{x = !r:>8}'\ndef f():\n  s = \"\"\"line one\n# not a comment\n\tindented   \nline four\"\"\"\n  return s\n";
        let out = fmt(source);
        assert!(out.contains("x = f'{x = !r:>8}'"), "{out}");
        assert!(
            out.contains("    s = \"\"\"line one\n# not a comment\n\tindented   \nline four\"\"\""),
            "{out}"
        );
        assert_eq!(fmt(&out), out);
    }

    #[test]
    fn dialect_marker_line_1_is_byte_for_byte_preserved() {
        let source = "  #archx:version=1,dialect=compat  \nx=1\n";
        let out = fmt(source);
        assert_eq!(
            out.lines().next().unwrap(),
            "  #archx:version=1,dialect=compat  "
        );
        assert_eq!(out.lines().nth(1), Some("x = 1"));
        assert_eq!(fmt(&out), out);
    }

    #[test]
    fn native_constructs_keep_their_dialect_syntax() {
        let source = "# archx: dialect=native, version=1\n\
@archx.unsafe(\"proven\")\n\
fn f(x:Result[i64,str])->Result[i64,str]:\n\
\tfor i in 0..10 step-1:\n\
\t\tmatch x:\n\
\t\t\tcase Ok(v) if v>=0:\n\
\t\t\t\treturn Ok(v+1)\n\
\t\t\tcase -1:\n\
\t\t\t\treturn Err(\"no\")\n\
\treturn Err(\"e\")\n";
        let out = fmt(source);
        for expected in [
            "@archx.unsafe(\"proven\")",
            "fn f(x: Result[i64, str]) -> Result[i64, str]:",
            "for i in 0..10 step -1:",
            "case Ok(v) if v >= 0:",
            "return Ok(v + 1)",
            "case -1:",
            "return Err(\"no\")",
        ] {
            assert!(out.contains(expected), "missing {expected:?} in:\n{out}");
        }
        assert_eq!(fmt(&out), out);
    }

    #[test]
    fn compat_constructs_and_spacing_categories() {
        let source = r#"# archx: dialect=compat, version=1
def f(a,b=2,c:int = 3):
  d={"k":1}
  s=xs[1 : 2 : 3]
  t=xs[:]
  q=sorted(xs,key=lambda v:-v,reverse=True)
  try:
    print(d,s,t,q)
  except (ValueError,TypeError) as e:
    raise
"#;
        let out = fmt(source);
        for expected in [
            "def f(a, b=2, c: int = 3):",
            "d = {\"k\": 1}",
            "s = xs[1:2:3]",
            "t = xs[:]",
            "q = sorted(xs, key=lambda v: -v, reverse=True)",
            "except (ValueError, TypeError) as e:",
        ] {
            assert!(out.contains(expected), "missing {expected:?} in:\n{out}");
        }
        assert_eq!(fmt(&out), out);
    }

    #[test]
    fn plain_python_without_directive_formats_as_compat() {
        assert_eq!(fmt("x=1\nprint( x )\n"), "x = 1\nprint(x)\n");
        assert_eq!(fmt(""), "");
        assert_eq!(fmt("   \n\t\n"), "");
        assert_eq!(
            fmt("# only a comment\nprint(1)\n"),
            "# only a comment\nprint(1)\n"
        );
    }

    #[test]
    fn token_merging_and_cpython_number_attribute_edge_cases() {
        let source = "# archx: dialect=compat, version=1\nx=1 .real\ny=(1).real\nz=(step*73)\nw=a-b\n";
        let expected = "# archx: dialect=compat, version=1\nx = 1 .real\ny = (1).real\nz = (step * 73)\nw = a - b\n";
        assert_eq!(fmt(source), expected);
        assert_idempotent(source);
    }

    #[test]
    fn syntax_errors_are_reported_and_not_formatted() {
        let err = format_source("# archx: dialect=compat, version=1\ndef f(:\n    pass\n", None)
            .unwrap_err();
        assert!(err.code.is_some());
        assert!(!err.message.is_empty());
        let err = format_source("# archx: dialect=bogus, version=1\nx=1\n", None).unwrap_err();
        assert_eq!(err.code, Some(Code::MalformedDirective));
    }

    #[test]
    fn crlf_outside_strings_normalizes_but_string_bytes_are_kept() {
        let source = "# archx: dialect=compat, version=1\r\nx=1\r\ndef f():\r\n    s=\"\"\"a\r\nb\"\"\"\r\n    return s\r\n";
        let out = fmt(source);
        assert!(out.starts_with("# archx: dialect=compat, version=1\nx = 1\ndef f():\n"));
        assert!(out.contains("s = \"\"\"a\r\nb\"\"\"\n"));
        assert_eq!(fmt(&out), out);
    }

    #[test]
    fn bracket_continuation_indentation_is_canonical_and_idempotent() {
        let source = "# archx: dialect=native, version=1\nlet xs = [\n  1,\n     2,\n ]\nfn f(\n  a: int,\n  b: list[int],\n) -> int:\n  return a\n";
        let expected = "# archx: dialect=native, version=1\nlet xs = [\n    1,\n    2,\n]\nfn f(\n    a: int,\n    b: list[int],\n) -> int:\n    return a\n";
        assert_eq!(fmt(source), expected);
        assert_idempotent(source);
    }
}
