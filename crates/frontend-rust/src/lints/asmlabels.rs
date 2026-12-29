//! `named_asm_labels` and `binary_asm_labels`, denied by default: a label in
//! the template of an `asm!`. The compiler may copy a function or leave it
//! out, so a named label can be defined twice or not at all; a local label is
//! a number. One of the digits `0` and `1` alone, which x86's Intel syntax
//! reads as a binary number in `0b`, is `binary_asm_labels`.
//!
//! After rustc's `AsmLabels`: each statement of a template, which ends at a
//! `;` or its line's end, begins with its labels. A `{..}` of a template that
//! is not `raw` may be any name. A `global_asm!` and a naked function that is
//! not generic are assembled once, and may name what they define.

use super::{Lint, Linter};
use crate::configuration::Platform;
use crate::names::walk::parents;
use crate::syntax::{Kind, NodeId, asm_option};
use crate::types::Typed;
use crate::types::asm::template_text;

pub const NAMED: &str = "avoid using named labels in inline assembly";
pub const BINARY: &str =
    "avoid using labels containing only the digits `0` and `1` in inline assembly";

/// The labels in the block at `node` of unit `file`, with their places.
pub(super) fn find(
    linter: &Linter<'_>,
    typed: &Typed,
    file: u32,
    node: NodeId,
) -> Vec<(Lint, u32, &'static str)> {
    let source = &linter.k.files[file as usize];
    let ast = &source.ast;
    let mut found = Vec::new();
    let Kind::InlineAsm {
        templates, options, ..
    } = ast.node(node).kind
    else {
        return found;
    };
    let has = |bit| options & bit != 0;
    if has(asm_option::GLOBAL) || has(asm_option::NAKED) && !is_generic(linter, typed, file, node) {
        return found;
    }
    let intel = linter.expanded.state.config.platform == Platform::X86_64Linux
        && !has(asm_option::ATT_SYNTAX);
    for &template in ast.list(templates) {
        let template = NodeId::from_index(template);
        let span = ast.node(template).span;
        let Some(text) = template_text(ast, &source.text, template) else {
            continue;
        };
        labels(&text, has(asm_option::RAW), |label, binary| {
            let (lint, message) = match binary {
                true if !intel => return,
                true => (Lint::BinaryAsmLabels, BINARY),
                false => (Lint::NamedAsmLabels, NAMED),
            };
            let written = source.text[span.range()].find(label).unwrap_or(0);
            found.push((lint, span.lo + written as u32, message));
        });
    }
    found
}

/// Whether the function whose body holds `node` of unit `file` has type or
/// const parameters, its impl's included.
fn is_generic(linter: &Linter<'_>, typed: &Typed, file: u32, node: NodeId) -> bool {
    let ast = &linter.k.files[file as usize].ast;
    let parent = parents(ast, ast.root());
    let mut around = Some(node.index());
    while let Some(at) = around {
        let mut functions = typed.functions.iter();
        if let Some(function) = functions.find(|function| function.body == (file, at)) {
            return !typed.params_of(function.def).is_empty();
        }
        around = parent.get(&at).copied();
    }
    false
}

/// Gives each label of a template, and whether it is one of the digits `0`
/// and `1` alone.
fn labels<'t>(template: &'t str, raw: bool, mut label: impl FnMut(&'t str, bool)) {
    for statement in template.split(['\n', ';']) {
        let statement = statement.split("//").next().unwrap_or(statement);
        let mut parts = statement.split(':').peekable();
        while let Some(part) = parts.next() {
            // (What follows the last colon is the instruction.)
            if parts.peek().is_none() {
                break;
            }
            match binary_label(part.trim(), raw) {
                Some(binary) => label(part.trim(), binary),
                None => break,
            }
        }
    }
}

/// Whether `text` is a binary label, or [`None`] if it is no label that a
/// lint is about.
fn binary_label(text: &str, raw: bool) -> Option<bool> {
    let first = text.chars().next()?;
    let mut binary = matches!(first, '0' | '1');
    let mut in_braces = !raw && first == '{';
    if !binary && !in_braces && !(first.is_ascii_alphabetic() || matches!(first, '.' | '_')) {
        return None;
    }
    for c in text.chars().skip(1) {
        if in_braces {
            match c {
                '{' => return None,
                '}' => in_braces = false,
                _ => {}
            }
        } else if !raw && c == '{' {
            in_braces = true;
            binary = false;
        } else if !match binary {
            true => matches!(c, '0' | '1'),
            false => c.is_ascii_alphanumeric() || matches!(c, '_' | '$'),
        } {
            return None;
        }
    }
    Some(binary)
}

#[cfg(test)]
mod tests {
    use super::labels;

    fn all(template: &str, raw: bool) -> Vec<(&str, bool)> {
        let mut found = Vec::new();
        labels(template, raw, |label, binary| found.push((label, binary)));
        found
    }

    #[test]
    fn labels_begin_a_statement() {
        assert_eq!(
            all("a: b: nop; .c: nop", false),
            [("a", false), ("b", false), (".c", false)]
        );
        assert_eq!(all("nop a:", false), []);
        assert_eq!(all("mov rax, es:[rbx]\n_d1$:", false), [("_d1$", false)]);
        assert_eq!(all("nop // a:\n  // b:\n:", false), []);
        assert_eq!(all("a.b:", false), []);
    }

    #[test]
    fn digits_are_local_labels() {
        assert_eq!(all("2: jmp 2b", false), []);
        assert_eq!(all("0: 10:\n012:", false), [("0", true), ("10", true)]);
    }

    #[test]
    fn braces_stand_for_a_name() {
        assert_eq!(all("{}: 0{x}:", false), [("{}", false), ("0{x}", false)]);
        // (As in rustc, a format's colon ends a label too.)
        assert_eq!(all("{a:b}: nop", false), [("{a", false)]);
        assert_eq!(all("{}:", true), []);
        assert_eq!(all("a{}:", true), []);
    }
}
