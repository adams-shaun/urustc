//! `text_direction_codepoint_in_comment` and
//! `text_direction_codepoint_in_literal`, denied by default: characters that
//! change the direction of the text on screen, so that a comment or a literal
//! shows something other than what the compiler reads. As in rustc, the
//! literals' lint has the documentation comments, a literal is read wherever
//! the crate's source writes it (in a macro's input and in code that
//! configuration removes too), and the crate's own levels decide.

use super::{LResult, Lint, LintError, Linter};
use crate::lexer::{Lexer, TokenKind};

const IN_COMMENT: &str = "unicode codepoint changing visible direction of text present in comment";
const IN_DOC: &str = "unicode codepoint changing visible direction of text present in doc comment";
const IN_LITERAL: &str = "unicode codepoint changing visible direction of text present in literal";

/// Reports each comment and literal of the crate's source with such a
/// character.
pub(super) fn check(linter: &mut Linter<'_>) -> LResult<()> {
    if linter.silent() {
        return Ok(());
    }
    let mut found = Vec::new();
    for (file, source) in (0u32..).zip(&linter.k.files) {
        // (What expansion wrote follows the source.)
        let written = linter.expanded.state.files[file as usize].src_len as usize;
        let written = source.text.get(..written).unwrap_or("");
        if redirects(written) {
            for token in Lexer::at(written, 0).map_while(Result::ok) {
                use TokenKind::*;
                let (lint, message) = match token.kind {
                    LineComment | BlockComment => {
                        (Lint::TextDirectionCodepointInComment, IN_COMMENT)
                    }
                    OuterLineDoc | InnerLineDoc | OuterBlockDoc | InnerBlockDoc => {
                        (Lint::TextDirectionCodepointInLiteral, IN_DOC)
                    }
                    Whitespace => continue,
                    _ => (Lint::TextDirectionCodepointInLiteral, IN_LITERAL),
                };
                if redirects(&written[token.span.range()]) {
                    found.push((lint, LintError::new(file, token.span.lo, message)));
                }
            }
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    let levels = linter.levels(linter.k.root_def)?;
    for (lint, error) in found {
        linter.report(&levels, lint, error)?;
    }
    Ok(())
}

/// Whether `text` has one of U+202A to U+202E and U+2066 to U+2069.
fn redirects(text: &str) -> bool {
    if text.is_ascii() {
        return false;
    }
    let mut rest = text.as_bytes();
    // (Few files have a character that starts with this byte.)
    while rest.contains(&0xE2) {
        let at = rest.iter().position(|&byte| byte == 0xE2);
        rest = &rest[at.map_or(rest.len(), |at| at + 1)..];
        if matches!(rest, [0x80, 0xAA..=0xAE, ..] | [0x81, 0xA6..=0xA9, ..]) {
            return true;
        }
    }
    false
}
