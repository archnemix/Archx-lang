//! AX-113: formal EBNF grammar for both dialects, generated from one table compiled into the
//! compiler and validated against the real lexer/parser.
//!
//! Entry points used by the CLI and `tools/grammar_gen.py`:
//! - [`render`] produces the canonical Markdown body written to `docs/GRAMMAR.md`.
//! - [`selftest`] runs the structural/lexer contract plus differential dialect probes.
//! - [`validate_files`] checks that the grammar recognizer accepts every source file and agrees
//!   with the real parser on it.

mod contract;
mod probes;
mod recognize;
mod spec;

use std::fs;
use std::path::{Path, PathBuf};

use crate::dialect::Dialect;
use crate::lexer::Lexer;
use crate::parser::Parser;

/// Canonical generated grammar document body, emitted by `archx --grammar`.
pub fn render() -> String {
    spec::render()
}

/// Runs the grammar contract check and every differential probe.
pub fn selftest() -> Result<String, String> {
    let contract_summary = contract::check_current()
        .map_err(|errors| format!("grammar contract failed:\n  - {}", errors.join("\n  - ")))?;
    let grammar = spec::build_grammar();
    let mut failures = Vec::new();
    let all_probes = probes::probes();
    let mut accepted = 0usize;
    let mut rejected = 0usize;
    for probe in &all_probes {
        let lexed = Lexer::new(probe.source).tokenize();
        let (parser_ok, grammar_ok, detail) = match &lexed {
            Ok(tokens) => {
                let parser_result = Parser::new(tokens.clone(), probe.dialect).parse_program();
                let parser_ok = parser_result.is_ok();
                let grammar_ok = recognize::accepts(&grammar, tokens, probe.dialect);
                let detail = parser_result
                    .err()
                    .map(|diag| diag.message)
                    .unwrap_or_default();
                (parser_ok, grammar_ok, detail)
            }
            Err(diag) => (false, false, diag.message.clone()),
        };
        if parser_ok != probe.accept {
            failures.push(format!(
                "probe `{}` ({:?}): parser {} but expected {} ({})",
                probe.name,
                probe.dialect,
                if parser_ok { "accepted" } else { "rejected" },
                if probe.accept { "accept" } else { "reject" },
                detail
            ));
        }
        if grammar_ok != probe.accept {
            failures.push(format!(
                "probe `{}` ({:?}): grammar {} but expected {} (parser {})",
                probe.name,
                probe.dialect,
                if grammar_ok { "accepted" } else { "rejected" },
                if probe.accept { "accept" } else { "reject" },
                if parser_ok { "accepted" } else { "rejected" }
            ));
        }
        if probe.accept {
            accepted += 1;
        } else {
            rejected += 1;
        }
    }
    if failures.is_empty() {
        Ok(format!(
            "{contract_summary}; {} probes checked ({accepted} accept, {rejected} reject) and parser/grammar agree",
            all_probes.len()
        ))
    } else {
        Err(format!(
            "grammar differential probes failed:\n  - {}",
            failures.join("\n  - ")
        ))
    }
}

/// Validates one source string against the grammar and the parser.
fn validate_source(source: &str, dialect: Dialect) -> Result<usize, String> {
    let tokens = Lexer::new(source)
        .tokenize()
        .map_err(|diag| format!("lex error: {}", diag.message))?;
    let token_count = tokens.len();
    let grammar = spec::build_grammar();
    let grammar_ok = recognize::accepts(&grammar, &tokens, dialect);
    let parser_result = Parser::new(tokens, dialect).parse_program();
    let parser_ok = parser_result.is_ok();
    match (grammar_ok, parser_ok) {
        (true, true) => Ok(token_count),
        (false, true) => Err("grammar rejected source that the parser accepts".to_string()),
        (true, false) => Err(format!(
            "grammar accepted source that the parser rejects: {}",
            parser_result.err().map(|d| d.message).unwrap_or_default()
        )),
        (false, false) => Err(format!(
            "neither grammar nor parser accepts source: {}",
            parser_result.err().map(|d| d.message).unwrap_or_default()
        )),
    }
}

fn validate_file(path: &Path) -> Result<(Dialect, usize), String> {
    let source = fs::read_to_string(path)
        .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    let spec = match crate::dialect::parse_directive(&source) {
        Ok(Some(spec)) => spec,
        Ok(None) => {
            return Err(format!(
                "{} has no `# archx: dialect=..., version=1` directive",
                path.display()
            ))
        }
        Err(diag) => return Err(format!("{}: {}", path.display(), diag.message)),
    };
    let tokens = validate_source(&source, spec.dialect)
        .map_err(|err| format!("{}: {err}", path.display()))?;
    Ok((spec.dialect, tokens))
}

/// Validates every file path with the grammar recognizer, the real parser, and its directive's
/// dialect; returns a summary or every failure.
pub fn validate_files(paths: &[PathBuf]) -> Result<String, Vec<String>> {
    if paths.is_empty() {
        return Err(vec!["no input files supplied".to_string()]);
    }
    let mut failures = Vec::new();
    let mut total_tokens = 0usize;
    let mut compat = 0usize;
    let mut native = 0usize;
    for path in paths {
        match validate_file(path) {
            Ok((dialect, tokens)) => {
                total_tokens += tokens;
                match dialect {
                    Dialect::Compat => compat += 1,
                    Dialect::Native => native += 1,
                }
            }
            Err(err) => failures.push(err),
        }
    }
    if failures.is_empty() {
        Ok(format!(
            "validated {} files ({native} native, {compat} compat; {total_tokens} tokens): grammar accepted and matched parser",
            paths.len()
        ))
    } else {
        Err(failures)
    }
}
