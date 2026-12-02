//! Indentation-aware lexical scanner converting `.archx.lang` UTF-8 source into tokens with spans.

use crate::diag::{Diagnostic, Result, Span};
use crate::token::{Token, TokenKind};

/// An indentation-aware lexer, in the style of Python.
///
/// Layout rules:
/// - Blocks are opened by indenting and closed by dedenting (4 spaces per level; tabs before code error).
/// - Blank lines and comment-only lines do not affect indentation.
/// - Newlines inside `(...)` or `[...]` are ignored so expressions can span lines.
pub struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
    line: usize,
    col: usize,
    indent_stack: Vec<usize>,
    at_line_start: bool,
    bracket_depth: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src: src.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
            indent_stack: vec![0],
            at_line_start: true,
            bracket_depth: 0,
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>> {
        let mut tokens: Vec<Token> = Vec::new();

        loop {
            if self.at_line_start && self.bracket_depth == 0 {
                self.measure_and_emit_indent(&mut tokens)?;
                if self.at_line_start {
                    // The line was blank or a comment; look at the next line.
                    continue;
                }
            }

            self.skip_spaces();

            let Some(c) = self.peek() else {
                break;
            };

            let span = self.span();

            match c {
                b'\n' | b'\r' => {
                    self.bump();
                    if c == b'\r' && self.peek() == Some(b'\n') {
                        self.bump();
                    }
                    if self.bracket_depth == 0 {
                        tokens.push(Token::new(TokenKind::Newline, span));
                        self.at_line_start = true;
                    }
                }
                b'#' => self.skip_comment(),
                b'(' => {
                    self.bracket_depth += 1;
                    if self.bracket_depth > 256 {
                        return Err(Diagnostic::new(
                            "maximum bracket nesting depth (256) exceeded",
                            span,
                        ));
                    }
                    self.bump();
                    tokens.push(Token::new(TokenKind::LParen, span));
                }
                b')' => {
                    self.bracket_depth = self.bracket_depth.saturating_sub(1);
                    self.bump();
                    tokens.push(Token::new(TokenKind::RParen, span));
                }
                b'[' => {
                    self.bracket_depth += 1;
                    if self.bracket_depth > 256 {
                        return Err(Diagnostic::new(
                            "maximum bracket nesting depth (256) exceeded",
                            span,
                        ));
                    }
                    self.bump();
                    tokens.push(Token::new(TokenKind::LBracket, span));
                }
                b']' => {
                    self.bracket_depth = self.bracket_depth.saturating_sub(1);
                    self.bump();
                    tokens.push(Token::new(TokenKind::RBracket, span));
                }
                b'{' => {
                    self.bracket_depth += 1;
                    if self.bracket_depth > 256 {
                        return Err(Diagnostic::new(
                            "maximum bracket nesting depth (256) exceeded",
                            span,
                        ));
                    }
                    self.bump();
                    tokens.push(Token::new(TokenKind::LBrace, span));
                }
                b'}' => {
                    self.bracket_depth = self.bracket_depth.saturating_sub(1);
                    self.bump();
                    tokens.push(Token::new(TokenKind::RBrace, span));
                }
                b';' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::Semicolon, span));
                }
                b'@' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::At, span));
                }
                b',' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::Comma, span));
                }
                b'+' => {
                    self.bump();
                    if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::PlusEq, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Plus, span));
                    }
                }
                b'-' => {
                    self.bump();
                    if self.peek() == Some(b'>') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::Arrow, span));
                    } else if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::MinusEq, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Minus, span));
                    }
                }
                b'*' => {
                    self.bump();
                    if self.peek() == Some(b'*') {
                        self.bump();
                        if self.peek() == Some(b'=') {
                            self.bump();
                            tokens.push(Token::new(TokenKind::StarStarEq, span));
                        } else {
                            tokens.push(Token::new(TokenKind::StarStar, span));
                        }
                    } else if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::StarEq, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Star, span));
                    }
                }
                b'/' => {
                    self.bump();
                    if self.peek() == Some(b'/') {
                        self.bump();
                        if self.peek() == Some(b'=') {
                            self.bump();
                            tokens.push(Token::new(TokenKind::SlashSlashEq, span));
                        } else {
                            tokens.push(Token::new(TokenKind::SlashSlash, span));
                        }
                    } else if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::SlashEq, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Slash, span));
                    }
                }
                b'%' => {
                    self.bump();
                    if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::PercentEq, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Percent, span));
                    }
                }
                b'=' => {
                    self.bump();
                    if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::EqEq, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Eq, span));
                    }
                }
                b'!' => {
                    self.bump();
                    if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::NotEq, span));
                    } else {
                        return Err(Diagnostic::new(
                            "unexpected character `!` (use `not` for logical negation)",
                            span,
                        ));
                    }
                }
                b'<' => {
                    self.bump();
                    if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::Le, span));
                    } else if self.peek() == Some(b'<') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::Shl, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Lt, span));
                    }
                }
                b'>' => {
                    self.bump();
                    if self.peek() == Some(b'=') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::Ge, span));
                    } else if self.peek() == Some(b'>') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::Shr, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Gt, span));
                    }
                }
                b'.' => {
                    self.bump();
                    if self.peek() == Some(b'.') {
                        self.bump();
                        tokens.push(Token::new(TokenKind::DotDot, span));
                    } else {
                        tokens.push(Token::new(TokenKind::Dot, span));
                    }
                }
                b':' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::Colon, span));
                }
                b'|' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::Pipe, span));
                }
                b'&' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::Amp, span));
                }
                b'^' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::Caret, span));
                }
                b'~' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::Tilde, span));
                }
                b'"' | b'\'' => {
                    let value = self.lex_string(c)?;
                    tokens.push(Token::new(TokenKind::Str(value), span));
                }
                b'0'..=b'9' => {
                    let kind = self.lex_number()?;
                    tokens.push(Token::new(kind, span));
                }
                b'f' | b'F'
                    if matches!(self.src.get(self.pos + 1), Some(b'"') | Some(b'\'')) =>
                {
                    self.bump();
                    let quote = self.peek().unwrap();
                    let parts = self.lex_fstring(quote, span)?;
                    tokens.push(Token::new(TokenKind::FStr(parts), span));
                }
                c if is_ident_start(c) => {
                    let kind = self.lex_ident();
                    tokens.push(Token::new(kind, span));
                }
                _ => {
                    let ch = self.next_char();
                    return Err(Diagnostic::new(
                        format!("unexpected character `{ch}`"),
                        span,
                    ));
                }
            }
        }

        // Terminate the last logical line if the file does not end with a newline.
        let last_is_newline = tokens
            .last()
            .map(|token| token.kind == TokenKind::Newline)
            .unwrap_or(false);
        if !self.at_line_start && !last_is_newline {
            tokens.push(Token::new(TokenKind::Newline, self.span()));
        }

        // Close every open block at end of file.
        while self.indent_stack.len() > 1 {
            self.indent_stack.pop();
            tokens.push(Token::new(TokenKind::Dedent, self.span()));
        }

        tokens.push(Token::new(TokenKind::Eof, self.span()));
        Ok(tokens)
    }

    /// Measures the indentation at the start of a logical line and emits
    /// INDENT/DEDENT tokens as needed. Blank and comment-only lines are
    /// consumed without producing tokens or changing the indent stack.
    fn measure_and_emit_indent(&mut self, tokens: &mut Vec<Token>) -> Result<()> {
        let mut indent = 0usize;

        loop {
            match self.peek() {
                Some(b' ') => {
                    indent += 1;
                    self.bump();
                }
                Some(b'\t') => {
                    indent += 4 - (indent % 4);
                    self.bump();
                }
                _ => break,
            }
        }

        match self.peek() {
            None => {
                self.at_line_start = false;
                return Ok(());
            }
            Some(b'\n') | Some(b'\r') => {
                self.skip_line();
                return Ok(());
            }
            Some(b'#') => {
                self.skip_line();
                return Ok(());
            }
            _ => {}
        }

        let span = self.span();
        let top = *self.indent_stack.last().unwrap();

        if indent > top {
            if self.indent_stack.len() > 256 {
                return Err(Diagnostic::new(
                    "maximum block indentation depth (256) exceeded",
                    span,
                ));
            }
            self.indent_stack.push(indent);
            tokens.push(Token::new(TokenKind::Indent, span));
        } else if indent < top {
            while *self.indent_stack.last().unwrap() > indent {
                self.indent_stack.pop();
                tokens.push(Token::new(TokenKind::Dedent, span));
            }
            if *self.indent_stack.last().unwrap() != indent {
                return Err(Diagnostic::new(
                    "unindent does not match any outer indentation level",
                    span,
                ));
            }
        }

        self.at_line_start = false;
        Ok(())
    }

    fn skip_line(&mut self) {
        while let Some(c) = self.peek() {
            self.bump();
            if c == b'\n' {
                break;
            }
        }
    }

    fn skip_comment(&mut self) {
        while let Some(c) = self.peek() {
            if c == b'\n' {
                break;
            }
            self.bump();
        }
    }

    fn skip_spaces(&mut self) {
        while let Some(c) = self.peek() {
            if c == b' ' || c == b'\t' || c == b'\r' {
                self.bump();
            } else {
                break;
            }
        }
    }

    fn lex_ident(&mut self) -> TokenKind {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if is_ident_continue(c) {
                self.bump();
            } else {
                break;
            }
        }
        let text = std::str::from_utf8(&self.src[start..self.pos]).unwrap_or("");
        match text {
            // AX-015: `def` is the compat keyword, `fn` the native one. `func` remains accepted
            // as a synonym for `def` in the compat dialect (pre-AX-015 sources).
            "def" | "func" => TokenKind::Func,
            "fn" => TokenKind::NativeFn,
            // `pub` stays an identifier everywhere except immediately before a function
            // definition (`pub fn ...`); a plain `pub` as an expression or name keeps working.
            "pub" => TokenKind::Ident("pub".to_string()),
            "class" | "struct" => TokenKind::Struct,
            "region" => TokenKind::Region,
            "with" => TokenKind::With,
            "pass" => TokenKind::Pass,
            "assert" => TokenKind::Assert,
            "del" => TokenKind::Del,
            "global" => TokenKind::Global,
            "let" => TokenKind::Let,
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "elif" => TokenKind::Elif,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,
            "lambda" => TokenKind::Lambda,
            "True" | "true" => TokenKind::Bool(true),
            "False" | "false" => TokenKind::Bool(false),
            "None" => TokenKind::NoneLit,
            _ => TokenKind::Ident(text.to_string()),
        }
    }

    fn lex_digits_with_underscores(&mut self, buf: &mut String, start_span: Span) -> Result<()> {
        let mut prev_underscore = false;
        let mut any_digit = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                buf.push(c as char);
                prev_underscore = false;
                any_digit = true;
                self.bump();
            } else if c == b'_' {
                if !any_digit || prev_underscore {
                    return Err(Diagnostic::new(
                        "invalid `_` in numeric literal",
                        start_span,
                    ));
                }
                prev_underscore = true;
                self.bump();
            } else {
                break;
            }
        }
        if prev_underscore || !any_digit {
            return Err(Diagnostic::new("invalid numeric literal", start_span));
        }
        Ok(())
    }

    fn lex_number(&mut self) -> Result<TokenKind> {
        let start_span = self.span();
        let mut clean = String::new();
        self.lex_digits_with_underscores(&mut clean, start_span)?;

        let mut is_float = false;
        if self.peek() == Some(b'.')
            && self.src.get(self.pos + 1) != Some(&b'.')
            && !self
                .src
                .get(self.pos + 1)
                .map_or(false, |&b| is_ident_start(b))
        {
            is_float = true;
            self.bump();
            clean.push('.');
            if matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.lex_digits_with_underscores(&mut clean, start_span)?;
            } else {
                clean.push('0');
            }
        }

        if matches!(self.peek(), Some(b'e') | Some(b'E')) {
            is_float = true;
            let e = self.bump().unwrap() as char;
            clean.push(e);
            if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                clean.push(self.bump().unwrap() as char);
            }
            self.lex_digits_with_underscores(&mut clean, start_span)?;
        }

        if let Some(c) = self.peek() {
            if is_ident_start(c) {
                return Err(Diagnostic::new(
                    format!("invalid number literal `{clean}`"),
                    self.span(),
                ));
            }
        }

        if is_float {
            let v = clean.parse::<f64>().map_err(|_| {
                Diagnostic::new(format!("invalid float literal `{clean}`"), start_span)
            })?;
            if !v.is_finite() {
                return Err(Diagnostic::new(
                    format!("float literal `{clean}` overflows 64-bit float"),
                    start_span,
                ));
            }
            Ok(TokenKind::Float(v))
        } else {
            // A decimal literal that does not fit `i64` is not a lexing error: compat modules grow
            // it to a bigint and native modules reject it (AX-027). The parser owns that decision.
            match clean.parse::<i64>() {
                Ok(v) => Ok(TokenKind::Int(v)),
                Err(_) => Ok(TokenKind::BigInt(clean)),
            }
        }
    }

    fn lex_fstring(&mut self, quote: u8, start_span: Span) -> Result<Vec<(bool, String)>> {
        self.bump(); // opening quote
        let mut parts = Vec::new();
        let mut lit = String::new();

        loop {
            let Some(c) = self.peek() else {
                return Err(Diagnostic::new("unterminated f-string literal", start_span));
            };
            if c == b'\n' {
                return Err(Diagnostic::new(
                    "unterminated f-string literal (newline inside f-string)",
                    start_span,
                ));
            }
            if c == quote {
                self.bump();
                if !lit.is_empty() {
                    parts.push((false, lit));
                }
                return Ok(parts);
            }
            if c == b'{' {
                self.bump();
                if self.peek() == Some(b'{') {
                    self.bump();
                    lit.push('{');
                    continue;
                }
                if !lit.is_empty() {
                    parts.push((false, std::mem::take(&mut lit)));
                }
                let expr_span = self.span();
                let mut expr_src = String::new();
                let mut depth = 1usize;
                let mut in_str: Option<u8> = None;
                while depth > 0 {
                    let Some(ec) = self.peek() else {
                        return Err(Diagnostic::new(
                            "unterminated `{...}` in f-string",
                            expr_span,
                        ));
                    };
                    if ec == b'\n' {
                        return Err(Diagnostic::new(
                            "newline inside f-string `{...}` expression",
                            expr_span,
                        ));
                    }
                    if let Some(sq) = in_str {
                        let ch = self.next_char();
                        expr_src.push(ch);
                        if ch == '\\' {
                            if let Some(_) = self.peek() {
                                expr_src.push(self.next_char());
                            }
                        } else if ch as u8 == sq {
                            in_str = None;
                        }
                    } else {
                        match ec {
                            b'\'' | b'"' => {
                                in_str = Some(ec);
                                expr_src.push(self.next_char());
                            }
                            b'{' => {
                                depth += 1;
                                expr_src.push(self.next_char());
                            }
                            b'}' => {
                                depth -= 1;
                                if depth == 0 {
                                    self.bump();
                                } else {
                                    expr_src.push(self.next_char());
                                }
                            }
                            _ => expr_src.push(self.next_char()),
                        }
                    }
                }
                if expr_src.trim().is_empty() {
                    return Err(Diagnostic::new(
                        "f-string: empty expression not allowed",
                        expr_span,
                    ));
                }
                // Split `expr:spec` at the first top-level `:` so `{x:>8}` and `{d['a']}` both work.
                // The colon is encoded as a leading `:` on the payload, which the parser splits.
                let mut split_at: Option<usize> = None;
                {
                    let bytes = expr_src.as_bytes();
                    let mut depth = 0i32;
                    let mut quote: Option<u8> = None;
                    let mut i = 0usize;
                    while i < bytes.len() {
                        let b = bytes[i];
                        if let Some(q) = quote {
                            if b == b'\\' {
                                i += 1;
                            } else if b == q {
                                quote = None;
                            }
                        } else {
                            match b {
                                b'\'' | b'"' => quote = Some(b),
                                b'(' | b'[' | b'{' => depth += 1,
                                b')' | b']' | b'}' => depth -= 1,
                                b':' if depth == 0 => {
                                    split_at = Some(i);
                                    break;
                                }
                                _ => {}
                            }
                        }
                        i += 1;
                    }
                }
                const SEP: char = '\u{1}';
                match split_at {
                    Some(i) => {
                        let body = expr_src[..i].to_string();
                        let spec = expr_src[i + 1..].to_string();
                        parts.push((true, format!("{body}{SEP}{spec}")));
                    }
                    None => parts.push((true, expr_src)),
                }
                continue;
            }
            if c == b'}' {
                self.bump();
                if self.peek() == Some(b'}') {
                    self.bump();
                    lit.push('}');
                    continue;
                }
                return Err(Diagnostic::new(
                    "single `}` is not allowed in f-string (use `}}`)",
                    self.span(),
                ));
            }
            if c == b'\\' {
                self.bump();
                let Some(esc) = self.peek() else {
                    return Err(Diagnostic::new("unterminated f-string literal", start_span));
                };
                self.bump();
                match esc {
                    b'n' => lit.push('\n'),
                    b't' => lit.push('\t'),
                    b'r' => lit.push('\r'),
                    b'\\' => lit.push('\\'),
                    b'\'' => lit.push('\''),
                    b'"' => lit.push('"'),
                    b'0' => lit.push('\0'),
                    _ => {
                        return Err(Diagnostic::new(
                            format!("unknown escape sequence `\\{}`", esc as char),
                            self.span(),
                        ));
                    }
                }
            } else {
                lit.push(self.next_char());
            }
        }
    }

    fn lex_string(&mut self, quote: u8) -> Result<String> {
        let start_span = self.span();
        // Triple-quoted strings (`"""..."""` / `'''...'''`) may span lines; they are lexed by
        // the same loop, with the terminator being three quotes instead of one.
        let triple = self.src.get(self.pos + 1) == Some(&quote)
            && self.src.get(self.pos + 2) == Some(&quote);
        let quotes = if triple { 3 } else { 1 };
        for _ in 0..quotes {
            self.bump();
        }

        let mut value = String::new();
        loop {
            let Some(c) = self.peek() else {
                return Err(Diagnostic::new("unterminated string literal", start_span));
            };

            if c == b'\n' && !triple {
                return Err(Diagnostic::new(
                    "unterminated string literal (newline inside string)",
                    start_span,
                ));
            }

            if c == quote {
                if !triple {
                    self.bump();
                    return Ok(value);
                }
                let rest = self.src.get(self.pos..self.pos + 3);
                if rest == Some(&[quote, quote, quote][..]) {
                    for _ in 0..3 {
                        self.bump();
                    }
                    return Ok(value);
                }
                // A lone quote inside a triple-quoted string is just a character.
                self.bump();
                value.push(quote as char);
                continue;
            }

            if c == b'\\' {
                self.bump();
                let Some(esc) = self.peek() else {
                    return Err(Diagnostic::new("unterminated string literal", start_span));
                };
                self.bump();
                match esc {
                    b'n' => value.push('\n'),
                    b't' => value.push('\t'),
                    b'r' => value.push('\r'),
                    b'\\' => value.push('\\'),
                    b'\'' => value.push('\''),
                    b'"' => value.push('"'),
                    b'0' => value.push('\0'),
                    _ => {
                        return Err(Diagnostic::new(
                            format!("unknown escape sequence `\\{}`", esc as char),
                            self.span(),
                        ));
                    }
                }
            } else {
                let ch = self.next_char();
                value.push(ch);
            }
        }
    }

    fn next_char(&mut self) -> char {
        let rest = std::str::from_utf8(&self.src[self.pos..]).unwrap();
        let ch = rest.chars().next().unwrap();
        for _ in 0..ch.len_utf8() {
            self.bump();
        }
        ch
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let c = self.src.get(self.pos).copied()?;
        self.pos += 1;
        if c == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn span(&self) -> Span {
        Span::new(self.line, self.col)
    }
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}

fn is_ident_continue(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<TokenKind> {
        Lexer::new(src)
            .tokenize()
            .unwrap()
            .into_iter()
            .map(|token| token.kind)
            .collect()
    }

    #[test]
    fn indents_and_dedents() {
        let k = kinds("func main():\n    print(\"hi\")\n");
        assert_eq!(k[0], TokenKind::Func);
        assert_eq!(k[1], TokenKind::Ident("main".into()));
        assert_eq!(k[2], TokenKind::LParen);
        assert_eq!(k[3], TokenKind::RParen);
        assert_eq!(k[4], TokenKind::Colon);
        assert_eq!(k[5], TokenKind::Newline);
        assert_eq!(k[6], TokenKind::Indent);
        assert_eq!(k[7], TokenKind::Ident("print".into()));
        assert_eq!(k[8], TokenKind::LParen);
        assert_eq!(k[9], TokenKind::Str("hi".into()));
        assert_eq!(k[10], TokenKind::RParen);
        assert_eq!(k[11], TokenKind::Newline);
        assert_eq!(k[12], TokenKind::Dedent);
        assert_eq!(k[13], TokenKind::Eof);
    }

    #[test]
    fn strings_with_both_quote_styles() {
        let k = kinds("print('a')\nprint(\"b\")\n");
        assert!(k.iter().any(|t| *t == TokenKind::Str("a".into())));
        assert!(k.iter().any(|t| *t == TokenKind::Str("b".into())));
    }

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        let k = kinds("# top\n\nfunc main():\n    # inner\n    print(\"x\")\n");
        assert_eq!(k[0], TokenKind::Func);
        assert_eq!(k.iter().filter(|t| **t == TokenKind::Indent).count(), 1);
    }

    #[test]
    fn rejects_bad_unindent() {
        let result = Lexer::new("func main():\n        print(\"a\")\n    print(\"b\")\n").tokenize();
        assert!(result.is_err());
    }

    #[test]
    fn comparison_and_boolean_tokens() {
        let k = kinds("if a <= b and not c:\n    print(true)\n");
        assert_eq!(k[0], TokenKind::If);
        assert_eq!(k[1], TokenKind::Ident("a".into()));
        assert_eq!(k[2], TokenKind::Le);
        assert_eq!(k[3], TokenKind::Ident("b".into()));
        assert_eq!(k[4], TokenKind::And);
        assert_eq!(k[5], TokenKind::Not);
        assert_eq!(k[6], TokenKind::Ident("c".into()));
        assert!(k.iter().any(|t| *t == TokenKind::Bool(true)));
    }

    #[test]
    fn equality_operators() {
        let k = kinds("a == b\n");
        assert_eq!(k[0], TokenKind::Ident("a".into()));
        assert_eq!(k[1], TokenKind::EqEq);
        assert_eq!(k[2], TokenKind::Ident("b".into()));

        let k = kinds("a != b\n");
        assert_eq!(k[1], TokenKind::NotEq);
    }

    #[test]
    fn loop_tokens() {
        let k = kinds("for i in 0..10:\n    while i < 5:\n        i = i + 1\n        break\n    continue\n");
        assert_eq!(k[0], TokenKind::For);
        assert_eq!(k[1], TokenKind::Ident("i".into()));
        assert_eq!(k[2], TokenKind::In);
        assert_eq!(k[3], TokenKind::Int(0));
        assert_eq!(k[4], TokenKind::DotDot);
        assert_eq!(k[5], TokenKind::Int(10));
        assert!(k.iter().any(|t| *t == TokenKind::While));
        assert!(k.iter().any(|t| *t == TokenKind::Break));
        assert!(k.iter().any(|t| *t == TokenKind::Continue));
    }

    #[test]
    fn array_elif_and_compound_assign_tokens() {
        let k = kinds("let a = [0; 10]\nif x == 1:\n    a[0] += 2\nelif x == 2:\n    a[1] -= 3\n");
        assert!(k.iter().any(|t| *t == TokenKind::LBracket));
        assert!(k.iter().any(|t| *t == TokenKind::Semicolon));
        assert!(k.iter().any(|t| *t == TokenKind::RBracket));
        assert!(k.iter().any(|t| *t == TokenKind::PlusEq));
        assert!(k.iter().any(|t| *t == TokenKind::Elif));
        assert!(k.iter().any(|t| *t == TokenKind::MinusEq));
    }

    #[test]
    fn pythonic_keywords_floats_underscores_and_fstrings() {
        let k = kinds(
            "def f(x: float) -> None:\n    y = 1_000_000 // 3 + 2 ** 4\n    z = 3.14 + 1e-5\n    s = f\"v={x + 1.0} {{ok}}\"\n    assert True and not False\n    pass\n",
        );
        assert_eq!(k[0], TokenKind::Func);
        assert!(k.contains(&TokenKind::NoneLit));
        assert!(k.contains(&TokenKind::Int(1_000_000)));
        assert!(k.contains(&TokenKind::SlashSlash));
        assert!(k.contains(&TokenKind::StarStar));
        assert!(k.contains(&TokenKind::Float(3.14)));
        assert!(k.contains(&TokenKind::Assert));
        assert!(k.contains(&TokenKind::Pass));
        assert!(k.contains(&TokenKind::Bool(true)));
        assert!(k.contains(&TokenKind::Bool(false)));
        assert!(k.iter().any(|t| matches!(t, TokenKind::FStr(parts) if parts.len() == 3)));
    }
}
