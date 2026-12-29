//! Names of lints that no compiler has, given as options too.

#[allow(unknown_lints, a_lint_of_a_later_release)]
pub fn quiet() {}

// The first lint pass reads what configuration removes.
#[cfg(any())]
#[allow(tool::lint)]
struct Removed;
