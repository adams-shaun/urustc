//! `#[inline]`, `#[inline(always)]` and `#[inline(never)]`: their form,
//! their owners and what the backend is asked. The first of several takes
//! effect, and none does on a function that is called by its linker name.

use super::attrs::Target;
use super::{LResult, Levels, Lint, LintError, Linter, linkage};
use crate::attr::{AttrInput, AttrItem, Safety};
use crate::names::NONE;

const UNSAFE: &str = "inline attribute cannot use an unsafe wrapper";
const FORM: &str = "inline attribute requires exactly always or never";
const OWNER: &str = "inline attribute requires a function or closure";
const BODILESS: &str = "inline attribute on a function without a body has no effect";
const DUPLICATE: &str = "duplicate inline attribute";
const EXPORTED: &str = "`#[inline]` is ignored on externally exported functions";

/// The `#[inline]` attributes of one owner.
#[derive(Default)]
pub struct Inline<'a> {
    written: bool,
    /// Where the owner asks to be inlined.
    asked: Option<(u32, &'a Levels)>,
}

impl<'a> Inline<'a> {
    /// Takes in `item`, the attribute at `at` of `def`, a `target` that
    /// starts at `owner_at`, whose lint levels are `levels`.
    pub fn attribute(
        &mut self,
        linter: &mut Linter<'_>,
        (file, at): (u32, u32),
        (def, target, owner_at): (u32, Target, u32),
        item: &AttrItem,
        levels: &'a Levels,
    ) -> LResult<()> {
        let k = linter.k;
        let source = &k.files[file as usize];
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        let problem = |message: &'static str| LintError::new(file, at, message);
        if item.safety == Safety::Unsafe {
            return Err(problem(UNSAFE));
        }
        let hint = match item.input {
            AttrInput::Word => linkage::HINT_INLINE,
            AttrInput::Group(group) if !super::is_paren(forest, group) => {
                return Err(problem(super::LIST_PARENS));
            }
            AttrInput::Group(group) if super::is_inline_always(forest, src, group) => {
                linkage::HINT_ALWAYS
            }
            AttrInput::Group(group) if super::is_inline_list(forest, src, group) => {
                linkage::HINT_NEVER
            }
            // rustc only lints `#[inline = ..]`, and reads nothing in it.
            AttrInput::Value { .. } if k.hosted => {
                let lint = Lint::IllFormedAttributeInput;
                return linter.report(levels, lint, problem(FORM));
            }
            _ => return Err(problem(FORM)),
        };
        let unused = match target {
            Target::Function => super::attrs::is_bodiless(k, def).then_some(BODILESS),
            Target::Closure => None,
            Target::AssocConst => Some(OWNER),
            _ => return Err(problem(OWNER)),
        };
        if let Some(message) = unused {
            linter.report(levels, Lint::UnusedAttributes, problem(message))?;
        }
        if std::mem::replace(&mut self.written, true) {
            linter.report(levels, Lint::UnusedAttributes, problem(DUPLICATE))?;
        } else if target == Target::Closure {
            *linter.linkage.closures.entry((file, owner_at)).or_default() |= hint;
        } else if target == Target::Function && def != NONE {
            *linter.linkage.hints.entry(def).or_default() |= hint;
            self.asked = (hint != linkage::HINT_NEVER).then_some((at, levels));
        }
        Ok(())
    }

    /// Reports the request of an owner whose attributes in `file` export it.
    pub fn check_exported(self, linter: &mut Linter<'_>, file: u32) -> LResult<()> {
        match self.asked {
            Some((at, levels)) => {
                let ignored = LintError::new(file, at, EXPORTED);
                linter.report(levels, Lint::UnusedAttributes, ignored)
            }
            None => Ok(()),
        }
    }
}
