//! `#[optimize(size | speed | none)]`, a hint for one function or closure.
//! It is an error without exactly one of the words, twice, on anything
//! without a body of its own to compile, and as `none` beside an
//! `#[inline]` that asks for the opposite.

use std::hash::Hash;

use super::{LResult, LintError, elements, linkage};
use crate::attr::{AttrInput, AttrItem, Safety};
use crate::names::FxMap;
use crate::tree::{Delim, Forest};

const UNSAFE: &str = "`optimize` is not an unsafe attribute";
const FORM: &str = "malformed `optimize` attribute input";
const OWNER: &str = "the `optimize` attribute can only be applied to functions with a body";
const DUPLICATE: &str = "multiple `optimize` attributes";
const WITH_INLINE: &str = "`#[optimize(none)]` cannot be used with `#[inline]` attributes";

/// The `#[optimize]` attributes of one owner.
#[derive(Default)]
pub struct Optimize {
    written: bool,
    /// Where `optimize(none)` is.
    none: Option<u32>,
}

impl Optimize {
    /// Takes in `item`, the attribute at `at` of an owner that is
    /// `compiled`: a function with a body, or a closure.
    pub fn attribute(
        &mut self,
        (forest, src): (&Forest, &str),
        (file, at): (u32, u32),
        item: &AttrItem,
        compiled: bool,
    ) -> LResult<()> {
        let error = |message: &'static str| Err(LintError::new(file, at, message));
        if item.safety == Safety::Unsafe {
            return error(UNSAFE);
        }
        let hint = match item.input {
            AttrInput::Group(group) if forest.node(group).group() == Some(Delim::Paren) => {
                let mut list = elements(forest, group);
                match (list.next(), list.next()) {
                    (Some(one), None) if one.end == one.start + 1 => {
                        &src[forest.node(one.start).span.range()]
                    }
                    _ => return error(FORM),
                }
            }
            _ => return error(FORM),
        };
        if !matches!(hint, "size" | "speed" | "none") {
            return error(FORM);
        }
        if !compiled {
            return error(OWNER);
        }
        if std::mem::replace(&mut self.written, true) {
            return error(DUPLICATE);
        }
        self.none = (hint == "none").then_some(at);
        Ok(())
    }

    /// The entry in `hints` of `owner`, in `file`, once its other attributes
    /// are known: one that is not optimized is not inlined either. `size`
    /// and `speed` do not change what the optimizer does at the unit's level.
    pub fn settle<K: Eq + Hash>(
        self,
        hints: &mut FxMap<K, u8>,
        owner: K,
        file: u32,
    ) -> LResult<()> {
        let Some(at) = self.none else {
            return Ok(());
        };
        let hints = hints.entry(owner).or_default();
        if *hints & (linkage::HINT_INLINE | linkage::HINT_ALWAYS) != 0 {
            return Err(LintError::new(file, at, WITH_INLINE));
        }
        *hints |= linkage::HINT_NEVER;
        Ok(())
    }
}
