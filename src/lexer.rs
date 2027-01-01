//! Indentation-aware lexical scanner converting `.archx.lang` UTF-8 source into tokens with spans.

use crate::diag::{Diagnostic, Result, Span};
use crate::token::{FStrField, FStrTokenPart, Token, TokenKind};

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
                b'.' if matches!(self.src.get(self.pos + 1), Some(b'0'..=b'9')) => {
                    let kind = self.lex_number()?;
                    tokens.push(Token::new(kind, span));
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
                b'?' => {
                    self.bump();
                    tokens.push(Token::new(TokenKind::Question, span));
                }
                b'"' | b'\'' => {
                    let value = self.lex_string(c, false)?;
                    tokens.push(Token::new(TokenKind::Str(value), span));
                }
                b'0'..=b'9' => {
                    let kind = self.lex_number()?;
                    tokens.push(Token::new(kind, span));
                }
                b'r' | b'R'
                    if matches!(self.src.get(self.pos + 1), Some(b'"') | Some(b'\'')) =>
                {
                    self.bump();
                    let quote = self.peek().unwrap();
                    let value = self.lex_string(quote, true)?;
                    tokens.push(Token::new(TokenKind::Str(value), span));
                }
                b'f' | b'F'
                    if matches!(self.src.get(self.pos + 1), Some(b'"') | Some(b'\'')) =>
                {
                    self.bump();
                    let quote = self.peek().unwrap();
                    let parts = self.lex_fstring(quote, span, false)?;
                    tokens.push(Token::new(TokenKind::FStr(parts), span));
                }
                b'r' | b'R'
                    if matches!(self.src.get(self.pos + 1), Some(b'f') | Some(b'F'))
                        && matches!(self.src.get(self.pos + 2), Some(b'"') | Some(b'\'')) =>
                {
                    self.bump();
                    self.bump();
                    let quote = self.peek().unwrap();
                    let parts = self.lex_fstring(quote, span, true)?;
                    tokens.push(Token::new(TokenKind::FStr(parts), span));
                }
                b'f' | b'F'
                    if matches!(self.src.get(self.pos + 1), Some(b'r') | Some(b'R'))
                        && matches!(self.src.get(self.pos + 2), Some(b'"') | Some(b'\'')) =>
                {
                    self.bump();
                    self.bump();
                    let quote = self.peek().unwrap();
                    let parts = self.lex_fstring(quote, span, true)?;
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
            "class" => TokenKind::Class,
            "struct" => TokenKind::Struct,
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
            "try" => TokenKind::Try,
            "except" => TokenKind::Except,
            "finally" => TokenKind::Finally,
            "raise" => TokenKind::Raise,
            "yield" => TokenKind::Yield,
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
        let mut is_float = false;
        if self.peek() == Some(b'.') {
            // Leading-dot float (`.5`), dispatched from the `.` arm when a digit follows.
            self.bump();
            clean.push_str("0.");
            is_float = true;
            self.lex_digits_with_underscores(&mut clean, start_span)?;
        } else {
            self.lex_digits_with_underscores(&mut clean, start_span)?;
            if clean == "0" {
                if let Some(kind) = self.lex_radix_literal(start_span)? {
                    return Ok(kind);
                }
            }
        }

        if self.peek() == Some(b'.')
            && self.src.get(self.pos + 1) != Some(&b'.')
            && !self
                .src
                .get(self.pos + 1)
                .is_some_and(|&b| is_ident_start(b))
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

    /// Lexes the digits of a `0x`/`0o`/`0b` literal after the leading `0`, returning the
    /// token, or `None` when the next character is not a radix prefix. Python's rules:
    /// underscores may sit between digits (or right after the prefix), at least one digit
    /// is required, and a digit outside the radix (`0b102`) is an error rather than a
    /// second token. Values past `i64` become the same decimal `BigInt` token the decimal
    /// path emits, so compat grows them and native rejects them in the parser; past
    /// `u128` is a compile error (recorded in `docs/LIMITATIONS.md`).
    fn lex_radix_literal(&mut self, start_span: Span) -> Result<Option<TokenKind>> {
        let (radix, name): (u32, &str) = match self.peek() {
            Some(b'x' | b'X') => (16, "hexadecimal"),
            Some(b'o' | b'O') => (8, "octal"),
            Some(b'b' | b'B') => (2, "binary"),
            _ => return Ok(None),
        };
        // Precise per-radix message (not `format!("invalid {name} literal")`): a template
        // with a hole cannot classify in `diagnose.rs`, whose fragments must appear verbatim
        // in both the template and the rendered message (`tests/error_codes.rs`).
        let invalid_msg = match name {
            "hexadecimal" => "invalid hexadecimal literal",
            "octal" => "invalid octal literal",
            _ => "invalid binary literal",
        };
        self.bump();
        let mut value: u128 = 0;
        let mut any_digit = false;
        let mut prev_underscore = false;
        while let Some(c) = self.peek() {
            if c == b'_' {
                if prev_underscore {
                    return Err(Diagnostic::new(
                        invalid_msg,
                        start_span,
                    ));
                }
                prev_underscore = true;
                self.bump();
                continue;
            }
            match (c as char).to_digit(radix) {
                Some(d) => {
                    value = value
                        .checked_mul(radix as u128)
                        .and_then(|v| v.checked_add(u128::from(d)))
                        .ok_or_else(|| {
                            Diagnostic::new("integer literal too large", start_span)
                        })?;
                    any_digit = true;
                    prev_underscore = false;
                    self.bump();
                }
                None => break,
            }
        }
        if !any_digit || prev_underscore {
            return Err(Diagnostic::new(invalid_msg, start_span));
        }
        // A digit outside the radix or a letter glued to the literal (`0b102`, `0x1Fg`)
        // is one bad literal, not a valid literal followed by a second token.
        if matches!(self.peek(), Some(c) if c.is_ascii_digit() || is_ident_start(c)) {
            return Err(Diagnostic::new(invalid_msg, start_span));
        }
        Ok(Some(if value <= i64::MAX as u128 {
            TokenKind::Int(value as i64)
        } else {
            TokenKind::BigInt(value.to_string())
        }))
    }

    /// Decodes one escape sequence whose backslash has just been consumed, following the
    /// Python lexical grammar (§2.4.1.1): the simple escapes, up-to-three-digit octal,
    /// exactly two/four/eight hex digits for `\x`/`\u`/`\U`, backslash-newline line
    /// joining, and — like CPython — unrecognized escapes kept literally (backslash
    /// included) instead of rejected, so `"\d+"` means `\d+`. `\N{name}` is the one
    /// omission: it needs the Unicode name database, and a loud error beats a silently
    /// wrong literal value.
    ///
    /// Effect on the code: this and the raw-string branch are the whole escape change.
    /// Every program that compiled before keeps its values (the recognised escapes are
    /// unchanged, including `\0`); programs that errored on `\x41`-style escapes now
    /// compile with CPython's values. The one deliberate meaning change is octal:
    /// `"\0123"` used to read as NUL + `"123"` and now reads as CPython does, `"\n3"`.
    fn lex_escape(&mut self, out: &mut String, start_span: Span) -> Result<()> {
        let Some(esc) = self.peek() else {
            return Err(Diagnostic::new("unterminated string literal", start_span));
        };
        match esc {
            b'\n' => {
                self.bump();
            }
            b'n' => {
                self.bump();
                out.push('\n');
            }
            b't' => {
                self.bump();
                out.push('\t');
            }
            b'r' => {
                self.bump();
                out.push('\r');
            }
            b'a' => {
                self.bump();
                out.push('\x07');
            }
            b'b' => {
                self.bump();
                out.push('\x08');
            }
            b'f' => {
                self.bump();
                out.push('\x0c');
            }
            b'v' => {
                self.bump();
                out.push('\x0b');
            }
            b'\\' => {
                self.bump();
                out.push('\\');
            }
            b'\'' => {
                self.bump();
                out.push('\'');
            }
            b'"' => {
                self.bump();
                out.push('"');
            }
            b'0'..=b'7' => {
                let mut value: u32 = 0;
                for _ in 0..3 {
                    match self.peek() {
                        Some(c @ b'0'..=b'7') => {
                            value = value * 8 + u32::from(c - b'0');
                            self.bump();
                        }
                        _ => break,
                    }
                }
                // At most 0o777 = 511, always a valid scalar value.
                out.push(char::from_u32(value).unwrap());
            }
            b'x' => {
                self.bump();
                self.lex_unicode_escape(out, 2, b'x')?;
            }
            b'u' => {
                self.bump();
                self.lex_unicode_escape(out, 4, b'u')?;
            }
            b'U' => {
                self.bump();
                self.lex_unicode_escape(out, 8, b'U')?;
            }
            b'N' => {
                return Err(Diagnostic::new(
                    "unsupported escape sequence `\\N{...}`: Unicode character names are not implemented",
                    self.span(),
                ));
            }
            _ => {
                out.push('\\');
                out.push(self.next_char());
            }
        }
        Ok(())
    }

    /// Reads exactly `digits` hex digits for a `\x`/`\u`/`\U` escape and pushes the scalar.
    fn lex_unicode_escape(&mut self, out: &mut String, digits: usize, esc: u8) -> Result<()> {
        let mut value: u32 = 0;
        for _ in 0..digits {
            match self.peek().and_then(|c| (c as char).to_digit(16)) {
                Some(d) => {
                    value = value * 16 + d;
                    self.bump();
                }
                None => {
                    return Err(Diagnostic::new(
                        format!(
                            "invalid \\{} escape (exactly {} hex digits required)",
                            esc as char, digits
                        ),
                        self.span(),
                    ));
                }
            }
        }
        match char::from_u32(value) {
            Some(ch) => {
                out.push(ch);
                Ok(())
            }
            None => Err(Diagnostic::new(
                format!("invalid \\{} escape: value is not a Unicode scalar value", esc as char),
                self.span(),
            )),
        }
    }

    fn lex_fstring(&mut self, quote: u8, start_span: Span, raw: bool) -> Result<Vec<FStrTokenPart>> {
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
                    parts.push(FStrTokenPart::Lit(lit));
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
                    parts.push(FStrTokenPart::Lit(std::mem::take(&mut lit)));
                }
                let expr_span = self.span();
                // Scan the entire replacement field with a nested-aware raw scanner: braces inside
                // expressions, nested strings and nested f-strings (including Python 3.12's same-
                // quote reuse) must not terminate the field early.
                let rest = &self.src[self.pos..];
                let mut scan = FStrRawScan::new(rest);
                scan.skip_field_after_open().map_err(|msg| {
                    Diagnostic::new(fstr_scan_message(msg), expr_span)
                })?;
                let raw_end = scan.pos.saturating_sub(1); // exclude the field-closing `}`
                let consumed = scan.pos;
                let raw = std::str::from_utf8(&rest[..raw_end]).map_err(|_| {
                    Diagnostic::new("invalid UTF-8 inside f-string field", expr_span)
                })?;
                let field = split_fstr_field(raw).map_err(|msg| {
                    Diagnostic::new(format!("in f-string: {msg}"), expr_span)
                })?;
                if field.expr.trim().is_empty() {
                    return Err(Diagnostic::new(
                        "f-string: empty expression not allowed",
                        expr_span,
                    ));
                }
                for _ in 0..consumed {
                    self.bump();
                }
                parts.push(FStrTokenPart::Field(field));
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
                if raw {
                    // Same raw rules as `lex_string`: backslash literal, escaped quote
                    // kept as two characters and does not end the f-string.
                    lit.push('\\');
                    match self.peek() {
                        Some(q) if q == quote => {
                            lit.push(quote as char);
                            self.bump();
                        }
                        Some(b'\n') => {
                            lit.push('\n');
                            self.bump();
                        }
                        _ => {}
                    }
                    continue;
                }
                if self.peek().is_none() {
                    return Err(Diagnostic::new("unterminated f-string literal", start_span));
                }
                self.lex_escape(&mut lit, start_span)?;
            } else {
                lit.push(self.next_char());
            }
        }
    }

    fn lex_string(&mut self, quote: u8, raw: bool) -> Result<String> {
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
                if raw {
                    // Raw string: the backslash is an ordinary character, except that an
                    // escaped quote does not terminate the literal (both characters stay
                    // in the value) and backslash-newline stays as two characters while
                    // the literal continues on the next line — CPython's raw rules.
                    value.push('\\');
                    match self.peek() {
                        Some(q) if q == quote => {
                            value.push(quote as char);
                            self.bump();
                        }
                        Some(b'\n') => {
                            value.push('\n');
                            self.bump();
                        }
                        _ => {}
                    }
                    continue;
                }
                if self.peek().is_none() {
                    return Err(Diagnostic::new("unterminated string literal", start_span));
                }
                self.lex_escape(&mut value, start_span)?;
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

/// Scanner over the raw bytes of an f-string replacement field (or a nested f-string literal
/// inside one). It only tracks lexical shape — braces, quotes and nested f-strings — never Python
/// expression semantics, so same-quote nested f-strings (PEP 701) do not confuse field boundaries.
///
/// AX-102: `fmt` reuses the same scanner so f-strings (including nested fields) are kept as one
/// lossless verbatim token.
pub(crate) struct FStrRawScan<'a> {
    b: &'a [u8],
    pub(crate) pos: usize,
}

impl<'a> FStrRawScan<'a> {
    pub(crate) fn new(b: &'a [u8]) -> Self {
        Self { b, pos: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.pos).copied()
    }

    fn peek_n(&self, n: usize) -> Option<u8> {
        self.b.get(self.pos + n).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    /// If a quoted string or f-string starts here, returns `(prefix_len, is_fstring)`.
    fn starts_quoted(&self) -> Option<(usize, bool)> {
        let c = self.peek()?;
        if c == b'\'' || c == b'"' {
            return Some((0, false));
        }
        let q = |x: Option<u8>| matches!(x, Some(b'\'') | Some(b'"'));
        if matches!(c, b'f' | b'F') {
            if q(self.peek_n(1)) {
                return Some((1, true));
            }
            if matches!(self.peek_n(1), Some(b'r') | Some(b'R')) && q(self.peek_n(2)) {
                return Some((2, true));
            }
        }
        if matches!(c, b'r' | b'R') {
            if q(self.peek_n(1)) {
                return Some((1, false));
            }
            if matches!(self.peek_n(1), Some(b'f') | Some(b'F')) && q(self.peek_n(2)) {
                return Some((2, true));
            }
        }
        None
    }

    /// Skips an ordinary string literal starting at the opening quote.
    pub(crate) fn skip_plain_string(&mut self) -> std::result::Result<(), &'static str> {
        let q = self.bump().ok_or("unterminated string literal")?;
        let triple = self.peek() == Some(q) && self.peek_n(1) == Some(q);
        if triple {
            self.bump();
            self.bump();
        }
        loop {
            let c = self.peek().ok_or("unterminated string literal")?;
            if c == b'\\' {
                self.bump();
                if self.peek().is_none() {
                    return Err("unterminated string literal");
                }
                self.bump();
                continue;
            }
            if c == q {
                if !triple {
                    self.bump();
                    return Ok(());
                }
                if self.peek_n(1) == Some(q) && self.peek_n(2) == Some(q) {
                    self.bump();
                    self.bump();
                    self.bump();
                    return Ok(());
                }
                self.bump();
                continue;
            }
            if c == b'\n' && !triple {
                return Err("unterminated string literal (newline inside string)");
            }
            self.bump();
        }
    }

    /// Skips a nested f-string literal; `self.pos` is at the opening quote (the prefix was already
    /// consumed by the caller).
    pub(crate) fn skip_fstring_literal(&mut self) -> std::result::Result<(), &'static str> {
        let q = self.bump().ok_or("unterminated f-string literal")?;
        let triple = self.peek() == Some(q) && self.peek_n(1) == Some(q);
        if triple {
            self.bump();
            self.bump();
        }
        loop {
            let c = self.peek().ok_or("unterminated f-string literal")?;
            if c == b'\\' {
                self.bump();
                if self.peek().is_none() {
                    return Err("unterminated f-string literal");
                }
                self.bump();
                continue;
            }
            if c == q {
                if !triple {
                    self.bump();
                    return Ok(());
                }
                if self.peek_n(1) == Some(q) && self.peek_n(2) == Some(q) {
                    self.bump();
                    self.bump();
                    self.bump();
                    return Ok(());
                }
                self.bump();
                continue;
            }
            if c == b'{' {
                self.bump();
                if self.peek() == Some(b'{') {
                    self.bump();
                } else {
                    self.skip_field_after_open()?;
                }
                continue;
            }
            if c == b'}' {
                self.bump();
                if self.peek() == Some(b'}') {
                    self.bump();
                    continue;
                }
                return Err("single `}` is not allowed in f-string");
            }
            if c == b'\n' && !triple {
                return Err("newline inside f-string literal");
            }
            self.bump();
        }
    }

    /// Skips one replacement field after its opening `{` (which the caller consumed), consuming the
    /// matching closing `}`. Nested braces, strings and f-strings are skipped as units.
    fn skip_field_after_open(&mut self) -> std::result::Result<(), &'static str> {
        let mut depth = 1usize;
        loop {
            let c = self.peek().ok_or("unterminated `{...}` in f-string")?;
            if c == b'\n' {
                return Err("newline inside f-string `{...}` expression");
            }
            if let Some((plen, is_f)) = self.starts_quoted() {
                for _ in 0..plen {
                    self.bump();
                }
                if is_f {
                    self.skip_fstring_literal()?;
                } else {
                    self.skip_plain_string()?;
                }
                continue;
            }
            match c {
                b'{' => {
                    depth += 1;
                    self.bump();
                }
                b'}' => {
                    depth -= 1;
                    self.bump();
                    if depth == 0 {
                        return Ok(());
                    }
                }
                _ => {
                    self.bump();
                }
            }
        }
    }
}

/// Splits a raw format specification into literal text and nested `{expr}` replacement fields.
pub(crate) fn split_format_spec_template(
    raw: &str,
) -> std::result::Result<Vec<(bool, String)>, String> {
    let bytes = raw.as_bytes();
    let mut pos = 0usize;
    let mut lit = String::new();
    let mut out = Vec::new();
    while pos < bytes.len() {
        let c = bytes[pos];
        if c == b'{' {
            if bytes.get(pos + 1) == Some(&b'{') {
                lit.push('{');
                pos += 2;
                continue;
            }
            let mut scan = FStrRawScan::new(&bytes[pos + 1..]);
            scan.skip_field_after_open().map_err(|e| e.to_string())?;
            let content_len = scan.pos.saturating_sub(1);
            let content = std::str::from_utf8(&bytes[pos + 1..pos + 1 + content_len])
                .map_err(|_| "invalid UTF-8 in format spec field".to_string())?;
            if content.trim().is_empty() {
                return Err("empty expression not allowed in format spec".to_string());
            }
            if !lit.is_empty() {
                out.push((false, std::mem::take(&mut lit)));
            }
            out.push((true, content.to_string()));
            pos += 1 + scan.pos;
        } else if c == b'}' {
            if bytes.get(pos + 1) == Some(&b'}') {
                lit.push('}');
                pos += 2;
                continue;
            }
            return Err("single `}` is not allowed in format spec".to_string());
        } else {
            let ch = raw[pos..].chars().next().unwrap();
            lit.push(ch);
            pos += ch.len_utf8();
        }
    }
    if !lit.is_empty() {
        out.push((false, lit));
    }
    Ok(out)
}

fn fstr_scan_message(msg: &'static str) -> String {
    match msg {
        "unterminated `{...}` in f-string" => "unterminated `{...}` in f-string".to_string(),
        "newline inside f-string `{...}` expression" => {
            "newline inside f-string `{...}` expression".to_string()
        }
        other => format!("invalid f-string literal: {other}"),
    }
}

/// Splits one raw replacement field into `expr[=][!conv][:spec]`, preserving the exact debug
/// prefix text for `{expr=}` (Python includes the source text through `=`, including any spaces).
fn split_fstr_field(raw: &str) -> std::result::Result<FStrField, String> {
    let bytes = raw.as_bytes();
    let mut scan = FStrRawScan::new(bytes);
    let mut depth: i32 = 0;
    let mut colon: Option<usize> = None;
    let mut conv: Option<(usize, char)> = None;
    let mut debug_eq: Option<usize> = None;

    while scan.pos < bytes.len() {
        let c = scan.peek().unwrap();
        if let Some((plen, is_f)) = scan.starts_quoted() {
            for _ in 0..plen {
                scan.bump();
            }
            if is_f {
                scan.skip_fstring_literal().map_err(|e| e.to_string())?;
            } else {
                scan.skip_plain_string().map_err(|e| e.to_string())?;
            }
            continue;
        }
        match c {
            b'(' | b'[' | b'{' => {
                depth += 1;
                scan.bump();
            }
            b')' | b']' | b'}' => {
                if depth == 0 {
                    return Err("unmatched closing bracket in f-string expression".to_string());
                }
                depth -= 1;
                scan.bump();
            }
            b':' if depth == 0 => {
                colon = Some(scan.pos);
                break;
            }
            b'!' if depth == 0 => {
                if scan.peek_n(1) == Some(b'=') {
                    scan.bump();
                    scan.bump();
                } else {
                    let Some(ch) = scan.peek_n(1) else {
                        return Err("incomplete conversion in f-string".to_string());
                    };
                    if !matches!(ch, b'r' | b's' | b'a') {
                        return Err(format!(
                            "invalid conversion character `{}` (expected `r`, `s`, or `a`)",
                            ch as char
                        ));
                    }
                    if conv.is_some() {
                        return Err("multiple conversions in f-string field".to_string());
                    }
                    conv = Some((scan.pos, ch as char));
                    scan.bump();
                    scan.bump();
                }
            }
            b'=' if depth == 0 => {
                let prev = if scan.pos > 0 {
                    Some(bytes[scan.pos - 1])
                } else {
                    None
                };
                let next = scan.peek_n(1);
                let part_of_op = next == Some(b'=') || prev == Some(b'=')
                    || matches!(
                        prev,
                        Some(b'!')
                            | Some(b'<')
                            | Some(b'>')
                            | Some(b'+')
                            | Some(b'-')
                            | Some(b'*')
                            | Some(b'/')
                            | Some(b'%')
                            | Some(b'&')
                            | Some(b'|')
                            | Some(b'^')
                            | Some(b':')
                    );
                if part_of_op {
                    scan.bump();
                    if next == Some(b'=') {
                        scan.bump();
                    }
                } else {
                    if debug_eq.is_some() {
                        return Err("multiple debug `=` markers in f-string field".to_string());
                    }
                    debug_eq = Some(scan.pos);
                    scan.bump();
                }
            }
            _ => {
                scan.bump();
            }
        }
    }

    let tail_end = colon.unwrap_or(raw.len());
    let conv_pos = conv.map(|(i, _)| i);
    let expr_end = debug_eq.or(conv_pos).unwrap_or(tail_end);
    if let Some(ci) = conv_pos {
        if !raw[ci + 2..tail_end].chars().all(|c| c.is_whitespace()) {
            return Err("unexpected text after conversion in f-string field".to_string());
        }
    }
    let debug = if let Some(eq) = debug_eq {
        if let Some(ci) = conv_pos {
            if eq > ci {
                return Err("debug `=` must precede conversion in f-string field".to_string());
            }
        }
        let prefix_end = conv_pos.or(colon).unwrap_or(raw.len());
        if !raw[eq + 1..prefix_end].chars().all(|c| c.is_whitespace()) {
            return Err("unexpected text after debug `=` in f-string field".to_string());
        }
        Some(raw[..prefix_end].to_string())
    } else {
        None
    };
    let expr = raw[..expr_end].trim().to_string();
    let spec = colon.map(|c| raw[c + 1..].to_string());
    Ok(FStrField {
        debug,
        expr,
        conv: conv.map(|(_, ch)| ch),
        spec,
    })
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
        assert!(k.contains(&TokenKind::Bool(true)));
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
        assert!(k.contains(&TokenKind::While));
        assert!(k.contains(&TokenKind::Break));
        assert!(k.contains(&TokenKind::Continue));
    }

    #[test]
    fn array_elif_and_compound_assign_tokens() {
        let k = kinds("let a = [0; 10]\nif x == 1:\n    a[0] += 2\nelif x == 2:\n    a[1] -= 3\n");
        assert!(k.contains(&TokenKind::LBracket));
        assert!(k.contains(&TokenKind::Semicolon));
        assert!(k.contains(&TokenKind::RBracket));
        assert!(k.contains(&TokenKind::PlusEq));
        assert!(k.contains(&TokenKind::Elif));
        assert!(k.contains(&TokenKind::MinusEq));
    }

    #[test]
    #[allow(clippy::approx_constant)] // probes the lexer with the literal `3.14`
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

    #[test]
    fn python_escape_sequences() {
        // \xhh, \uhhhh, \Uhhhhhhhh, \a, and three-digit octal all decode; an
        // unrecognized escape (\d) is kept literally, backslash included (CPython).
        let k = kinds("\"\\x41\\u00e9\\U0001F600\\a\\101\\d\"");
        assert!(
            k.contains(&TokenKind::Str("A\u{e9}\u{1f600}\x07A\\d".into())),
            "escapes: {k:?}"
        );
        // Octal takes at most three digits: "\0123" is "\n" + "3", not NUL + "123".
        let k = kinds("\"\\0123\"");
        assert!(k.contains(&TokenKind::Str("\u{a}3".into())), "octal: {k:?}");
        // Backslash-newline is a line continuation inside a plain string.
        let k = kinds("\"ab\\\ncd\"");
        assert!(k.contains(&TokenKind::Str("abcd".into())), "continuation: {k:?}");
        // \x needs exactly two hex digits.
        assert!(Lexer::new("\"\\x4g\"").tokenize().is_err());
        assert!(Lexer::new("\"\\x41\"").tokenize().is_ok());
    }

    #[test]
    fn raw_string_prefixes() {
        let k = kinds("r\"\\n\\d+\"");
        assert!(k.contains(&TokenKind::Str("\\n\\d+".into())), "raw: {k:?}");
        // An escaped quote stays in the value and does not end a raw string.
        let k = kinds("r\"\\\"\"");
        assert!(k.contains(&TokenKind::Str("\\\"".into())), "raw quote: {k:?}");
        // rf/fr dispatch to the f-string lexer with raw literal parts.
        let k = kinds("rf\"\\n{x}\"");
        assert!(
            k.iter().any(|t| matches!(t, TokenKind::FStr(parts)
                if matches!(parts.first(), Some(FStrTokenPart::Lit(l)) if l == "\\n"))),
            "raw f-string: {k:?}"
        );
    }

    #[test]
    fn radix_literals() {
        let k = kinds("0xFF 0o17 0b101 0xFF_FF 0x_FF 0X1f");
        for want in [255, 15, 5, 65535, 31] {
            assert!(k.contains(&TokenKind::Int(want)), "radix {want}: {k:?}");
        }
        // A digit outside the radix, no digits, and a trailing underscore all error.
        for bad in ["0b102", "0x", "0o8", "0xFF_", "0x1Fg"] {
            assert!(Lexer::new(bad).tokenize().is_err(), "{bad} must be rejected");
        }
        // Past i64 the token is the decimal BigInt string, like oversized decimals.
        let k = kinds("0xFFFFFFFFFFFFFFFFF");
        assert!(
            k.contains(&TokenKind::BigInt("295147905179352825855".into())),
            "big radix: {k:?}"
        );
    }

    #[test]
    fn leading_dot_floats() {
        let k = kinds(".5");
        assert!(k.contains(&TokenKind::Float(0.5)), "leading dot: {k:?}");
        // `..` still lexes as the range operator, never as a float start.
        let k = kinds("1..5");
        assert!(k.contains(&TokenKind::DotDot), "range: {k:?}");
    }
}
