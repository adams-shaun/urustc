//! `unreachable_cfg_select_predicates`: the branches of a `cfg_select!`
//! that no configuration takes. One follows a wildcard, `true`, or both an
//! option and its negation, or asks for an option again. Like the
//! reference, a combination of predicates is passed over.

use super::State;
use crate::lexer::{Punct, TokenKind};
use crate::lints::Lint;
use crate::names::FxMap;
use crate::tree::{Delim, Forest, NodeKind};

const MESSAGE: &str = "unreachable configuration predicate";

/// What the predicate of a branch says.
pub(super) enum Says {
    Always,
    Never,
    /// That an option without a value is set, or (`false`) not.
    Option(String, bool),
    Other,
}

impl Says {
    /// What the predicate from node `at` up to `end` says.
    pub(super) fn of(forest: &Forest, text: &str, at: u32, end: u32) -> Says {
        let word = |at: u32| {
            let node = forest.node(at);
            let name = matches!(
                node.kind,
                NodeKind::Token(TokenKind::Ident | TokenKind::RawIdent)
            );
            name.then(|| &text[node.span.range()])
        };
        let Some(name) = word(at) else {
            return Says::Other;
        };
        let after = forest.node(at).after;
        match name {
            "_" | "true" if after == end => Says::Always,
            "false" if after == end => Says::Never,
            _ if after == end => Says::Option(plain(name), true),
            "not" if forest.node(after).kind == NodeKind::Group(Delim::Paren) => {
                let inner = forest.children(after);
                let mut last = inner.start;
                if last < inner.end {
                    last = forest.node(last).after;
                }
                if last < inner.end && forest.node(last).is_punct(Punct::Comma) {
                    last = forest.node(last).after;
                }
                match word(inner.start) {
                    Some(name) if last == inner.end && !matches!(name, "true" | "false") => {
                        Says::Option(plain(name), false)
                    }
                    _ => Says::Other,
                }
            }
            _ => Says::Other,
        }
    }
}

fn plain(name: &str) -> String {
    name.strip_prefix("r#").unwrap_or(name).to_owned()
}

impl State {
    /// Holds the lint for the predicates of one invocation that are never
    /// reached: its branches' offsets in unit `file` and what each says,
    /// under lint chain `link`.
    pub(super) fn hold_unreachable(&mut self, link: u32, file: u32, branches: &[(u32, Says)]) {
        let mut known: FxMap<&str, bool> = FxMap::default();
        let mut closed = false;
        for (at, says) in branches {
            let mut reached = !closed;
            match says {
                _ if closed => {}
                Says::Always => closed = true,
                // A later branch sees the option not as this one asks.
                Says::Option(name, set) => {
                    if let Some(before) = known.insert(name, !set) {
                        reached = before == *set;
                        closed = true;
                    }
                }
                Says::Never | Says::Other => {}
            }
            if !reached {
                self.hold_lint(
                    link,
                    Lint::UnreachableCfgSelectPredicates,
                    (file, *at),
                    MESSAGE.into(),
                );
            }
        }
    }
}
