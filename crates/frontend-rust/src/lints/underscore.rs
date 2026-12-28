//! `let_underscore_lock` and `let_underscore_drop_guard`, deny by default:
//! a `_` in the pattern of a `let`, or on the left of a destructuring
//! assignment, that matches a guard of a standard lock or a `DropGuard`. A
//! `_` binds nothing, so the guard is gone at the end of the statement and
//! not at the end of the scope. A `Result` of a lock's guard, as `lock()`
//! returns, counts as the guard.

use super::discard::Discard;
use super::{LResult, Levels, Lint, LintError, Linter};
use crate::metadata::DIAGNOSTIC_ROLE;
use crate::names::walk;
use crate::syntax::{Kind, NodeId};
use crate::types::Typed;
use crate::types::ty::{TyId, TyKind};

const LOCKS: [&str; 3] = ["MutexGuard", "RwLockReadGuard", "RwLockWriteGuard"];
const LOCK: &str = "non-binding let on a synchronization lock";
const GUARD: &str = "non-binding let on a `DropGuard`";

/// Lints every `_` of the statements in `unbound`, in body order.
pub fn check(
    linter: &mut Linter<'_>,
    typed: &Typed,
    unbound: &[Discard],
    scoped: &[Levels],
) -> LResult<()> {
    let role = |name| linter.k.imported.source_role(DIAGNOSTIC_ROLE, name);
    let locks = LOCKS.map(role);
    let (guard, result) = (role("DropGuard"), role("Result"));
    if unbound.is_empty() || guard.is_none() && locks.iter().all(Option::is_none) {
        return Ok(());
    }
    let nominal = |ty: TyId| match typed.types.kind(ty) {
        TyKind::Adt { def, targs, .. } => Some((def, typed.types.list(targs))),
        _ => None,
    };
    let lint_of = |ty: TyId| {
        let (def, targs) = nominal(ty)?;
        if Some(def) == guard {
            return Some((Lint::LetUnderscoreDropGuard, GUARD));
        }
        let held = match targs.first() {
            Some(&ok) if Some(def) == result => nominal(ok)?.0,
            _ => def,
        };
        (locks.contains(&Some(held))).then_some((Lint::LetUnderscoreLock, LOCK))
    };
    let (mut stack, mut below) = (Vec::new(), Vec::new());
    for statement in unbound {
        let source = &linter.k.files[statement.file as usize];
        let levels = match scoped.get(statement.scope as usize) {
            Some(&levels) => levels,
            None => linter.levels(statement.def)?,
        };
        stack.push(statement.expr);
        while let Some(node) = stack.pop() {
            let Some(node) = walk::active(&source.ast, &source.configured, node) else {
                continue;
            };
            if source.ast.node(node).kind != Kind::Wildcard {
                walk::children(&source.ast, node, &mut below);
                stack.extend(below.drain(..).rev());
                continue;
            }
            let ty = typed.node_types[statement.file as usize][node.index() as usize];
            if let Some((lint, message)) = lint_of(ty) {
                let at = source.ast.node(node).span.lo;
                linter.report(&levels, lint, LintError::new(statement.file, at, message))?;
            }
        }
    }
    Ok(())
}

/// Whether the pattern or assignee `node` can hold a `_`: it is more than
/// a name.
pub fn may_hold(ast: &crate::syntax::Ast, node: NodeId) -> bool {
    !matches!(
        ast.node(node).kind,
        Kind::Name | Kind::Binding { sub: None, .. }
    )
}
