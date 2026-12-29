//! `unreachable_code`, reported on request: allow by default here, warn
//! by default in rustc. Typing finds the first thing control does not reach
//! once it has left ([`crate::types::diverges`]), reported where it starts,
//! at its own levels: its attributes, those a macro wrote among them, are in
//! scope. A derived impl of a type with a `!` field is left alone.

use super::unsafeops::{Bodies, site_levels};
use super::{LResult, Lint, LintError, Linter};
use crate::types::diverges::Unreached;
use crate::types::foreign::UnsafeLint;

/// Reports the unreachable `site`.
pub fn report(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
    what: Unreached,
) -> LResult<()> {
    if linter.is_derived(linter.k.defs[site.def as usize].scope)? {
        return Ok(());
    }
    let levels = site_levels(linter, bodies, site)?;
    let message = match what {
        Unreached::Statement => "unreachable statement",
        Unreached::Expression => "unreachable expression",
        Unreached::Call => "unreachable call",
        Unreached::Arm => "unreachable arm",
        Unreached::Body => "unreachable block in `if` or `while` expression",
    };
    let error = LintError::new(site.file, site.offset, message);
    linter.report(&levels, Lint::UnreachableCode, error)
}
