//! `unused_crate_dependencies`, allowed by default: a crate that the command
//! line's `--extern NAME=PATH` gives and the source never names. Cargo asks
//! for the names instead of warnings (`--json=unused-externs-silent`), and
//! compares those of a package's targets.

use super::{LResult, Level, Lint, LintError, Linter};
use crate::session::Session;

/// What a client that asked for the names is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnusedExterns {
    /// The lint's level, as an option spells it.
    pub level: &'static str,
    /// Whether that level is an error's.
    pub denied: bool,
    /// In alphabetical order.
    pub names: Vec<String>,
}

/// Reports the unused crates of the command line, or returns them when
/// `session` asks for that.
pub fn check(
    linter: &mut Linter<'_>,
    session: &Session,
    krate: &str,
) -> LResult<Option<UnusedExterns>> {
    let k = linter.k;
    let root = k.root_of_crate(session.krate);
    let levels = linter.levels(k.modules[root as usize].def)?;
    let level = levels.level(Lint::UnusedCrateDependencies);
    if level == Level::Allow || session.externs.is_empty() && !session.tells_externs {
        return Ok(None);
    }
    let used = |name: &str| (k.names.find(name)).is_some_and(|name| k.used_externs.contains(&name));
    let mut names: Vec<String> = Vec::new();
    names.extend(session.externs.iter().filter(|name| !used(name)).cloned());
    names.sort_unstable();
    names.dedup();
    if session.tells_externs {
        return Ok(Some(UnusedExterns {
            level: match level {
                _ if levels.is_forced(Lint::UnusedCrateDependencies) => "force-warn",
                level => level.name(),
            },
            denied: level >= Level::Deny,
            names,
        }));
    }
    let file = k.modules[root as usize].file;
    let start = linter.crate_start(file);
    for name in names {
        let message = format!("extern crate `{name}` is unused in crate `{krate}`");
        let error = LintError::new(file, start, message);
        linter.report(&levels, Lint::UnusedCrateDependencies, error)?;
    }
    Ok(None)
}
