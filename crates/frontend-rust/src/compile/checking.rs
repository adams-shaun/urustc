//! The checks of an expanded crate, in rustc's order: its declarations and
//! types, its unsafety, then its bodies' lints and moves.

use super::{Compiled, Request, Stopped, View, report};
use crate::bodies;
use crate::drops::Plan;
use crate::expand::Expanded;
use crate::lints::{self, LResult, LintError, Linter, unsafeops};
use crate::loans;
use crate::names::Crate;
use crate::regions::{self, facts::Retained};
use crate::sysroot::{self, deprecation, deprecation::Deprecations};
use crate::types::{self, TResult, TypeError, Typed};
use std::cell::RefCell;
use std::sync::PoisonError;
use urc_common::compat::threads::Threads;

/// A typed crate and the witness proofs typing held for its semantic view.
type Checked = (Typed, Option<types::witness::Held<'static>>);

/// A library whose identity is one of its graph's crates.
const SELF_DEPENDENCY: &str = "duplicate or self metadata dependency";

/// The declaration checks before typing: the feature and intrinsic
/// checks, the item attribute contracts (each item's `#[must_use]`
/// first), the roles and linkage. A deprecated declaration's imports are
/// reported between the contract passes; the crate's deprecations, when
/// any, are returned for typing to report the value paths.
pub(super) fn declarations(
    linter: &mut Linter<'_>,
    request: &Request,
) -> LResult<Option<Deprecations>> {
    if request.cap_lints {
        linter.cap = lints::Level::Allow;
    }
    linter.source_core = request.source.provides();
    let named = lints::lintattrs::check_written(linter)?;
    linter.collect_expectations()?;
    lints::lintattrs::check_names(linter, &named)?;
    // The lints expansion found at `expect` fulfill their expectations.
    let expanded = linter.expanded;
    for expected in &expanded.state.expected_lints {
        let levels = linter.chain_levels(expected.link);
        let error = LintError::new(expected.file, expected.offset, expected.message.clone());
        linter.report(&levels, expected.lint, error)?;
    }
    lints::globs::check(linter)?;
    lints::imports::check(linter)?;
    sysroot::reservation::check(linter)?;
    sysroot::stability::check(linter)?;
    sysroot::intrinsics::check(linter)?;
    lints::targets::check(linter)?;
    lints::delimiters::check(linter)?;
    lints::unsafecode::check(linter)?;
    lints::attrs::check_must_use(linter)?;
    let found = deprecation::collect(linter, linter.expanded.state.staged)?;
    deprecation::check_imports(linter, &found)?;
    sysroot::impl_stability::check(linter)?;
    sysroot::impl_stability::check_constness(linter)?;
    lints::attrs::check_contracts(linter)?;
    lints::attrlits::check(linter)?;
    sysroot::roles::bind(linter)?;
    lints::linkage::check_items(linter)?;
    lints::linkage::name_host_imports(linter)?;
    lints::internal::check(linter)?;
    lints::syntaxgates::check(linter)?;
    lints::coroutines::check(linter)?;
    lints::editions::check_or_patterns(linter)?;
    lints::editions::check_legacy_syntax(linter)?;
    Ok(Some(found).filter(|found| deprecation::any(linter.k, found)))
}

/// Types the crate with typing's lint callbacks, returning the linter
/// with the result and the selected entry. An executable selects its
/// `main` between the item signatures and the bodies, as rustc checks the
/// entry before `typeck`.
pub(super) fn type_crate(
    expanded: &'static Expanded,
    request: &Request,
    linter: Option<Linter<'static>>,
    deprecations: Option<&Deprecations>,
) -> (
    Option<Linter<'static>>,
    TResult<Checked>,
    Option<crate::lower::Entry>,
) {
    let (view, threads) = (request.view, request.threads);
    let session = request.session.as_deref();
    let executable = request.library.is_none() && session.is_none_or(|session| session.program);
    let constants = view == View::Constants;
    let k = &expanded.krate;
    let mut entry = None;
    // The bodies' unsafety precedes the errors of typing's last checks
    // (`unsafe_op_in_unsafe_fn`'s uses where the views lint).
    let mut unsafe_bodies = unsafeops::Bodies::default();
    // Typing reports both the unsafety and the interface lints.
    let shared = RefCell::new(linter);
    let mut unsafe_lints =
        |kind: types::foreign::BodyLint, lint: &types::foreign::UnsafeLint| -> TResult<()> {
            let mut linter = shared.borrow_mut();
            let Some(linter) = linter.as_mut() else {
                return Ok(());
            };
            unsafeops::report(linter, &mut unsafe_bodies, kind, lint).map_err(static_type_error)
        };
    let deprecations = deprecations.filter(|_| {
        let linter = shared.borrow();
        linter.as_ref().is_some_and(|linter| !linter.silent())
    });
    let own_deprecated = deprecations.is_some_and(Deprecations::has_own);
    let mut deprecated = deprecations
        .map(|deprecations| deprecation::Reporter::new(deprecations, session.is_some()));
    // Pre-2021 `...` range patterns lint as typing reaches them.
    let ellipsis = shared.borrow().is_some()
        && (k.files.iter()).any(|f| !f.ast.ellipsis_ranges_from(0).is_empty());
    let unreachable = shared.borrow().as_ref().is_some_and(|l| l.asks_unreachable);
    let reports_sites =
        deprecated.is_some() || ellipsis || unreachable || expanded.state.config.session.is_some();
    let mut site_bodies = unsafeops::Bodies::default();
    let mut site_lints =
        |site: &types::foreign::UnsafeLint, lint: types::SiteLint| -> TResult<()> {
            let mut shared = shared.borrow_mut();
            let Some(linter) = shared.as_mut() else {
                return Ok(());
            };
            match (lint, deprecated.as_mut()) {
                (types::SiteLint::Deprecated(target), Some(reporter)) => reporter
                    .report(linter, site, target)
                    .map_err(static_type_error),
                (types::SiteLint::Deprecated(_), None) => Ok(()),
                (types::SiteLint::OverflowingLiteral(message), _) => {
                    lints::editions::overflowing_literal(linter, &mut site_bodies, site, message)
                        .map_err(static_type_error)
                }
                (types::SiteLint::EllipsisRange, _) => {
                    lints::editions::ellipsis_range(linter, &mut site_bodies, site)
                        .map_err(static_type_error)
                }
                (types::SiteLint::LifetimesBesideLate, _) => {
                    lints::unsafeops::lifetimes_beside_late(linter, &mut site_bodies, site)
                        .map_err(static_type_error)
                }
                (types::SiteLint::LeakCheck, _) => {
                    lints::unsafeops::leaking_overlap(linter, &mut site_bodies, site)
                        .map_err(static_type_error)
                }
                (types::SiteLint::NeverReceiver, _) => {
                    lints::unsafeops::never_receiver(linter, &mut site_bodies, site)
                        .map_err(static_type_error)
                }
                (types::SiteLint::NeverIntoUnsafe(message), _) => {
                    lints::unsafeops::never_into_unsafe(linter, &mut site_bodies, site, message)
                        .map_err(static_type_error)
                }
                (types::SiteLint::SingleFloat, _) => {
                    lints::unsafeops::single_float(linter, &mut site_bodies, site)
                        .map_err(static_type_error)
                }
                (types::SiteLint::BodilessPattern, _) => {
                    lints::unsafeops::bodiless_pattern(linter, &mut site_bodies, site)
                        .map_err(static_type_error)
                }
                (types::SiteLint::ParameterDefault, _) => {
                    lints::unsafeops::parameter_default(linter, &mut site_bodies, site)
                        .map_err(static_type_error)
                }
                (types::SiteLint::VariantOrAssociated, _) => {
                    lints::unsafeops::variant_or_associated(linter, site).map_err(static_type_error)
                }
                (types::SiteLint::Unreachable(what), _) => {
                    lints::unreachable::report(linter, &mut site_bodies, site, what)
                        .map_err(static_type_error)
                }
            }
        };
    // The interface lints follow the declarations, before the entry.
    let checked = types::check_crate(
        expanded,
        (view.is_semantic() || constants, view != View::Semantics),
        (
            constants,
            view == View::Types,
            view == View::Patterns,
            view == View::GenericSemantics,
        ),
        |types, def_ty, resolve, target_features, self_ty| {
            if let Some(linter) = shared.borrow_mut().as_mut() {
                lints::naming::check(linter).map_err(static_type_error)?;
                let declared = lints::interface::Declared {
                    types,
                    self_ty,
                    resolve,
                };
                lints::interface::check_interface(linter, declared).map_err(static_type_error)?;
            }
            // A `#![no_main]` crate has no entry (the consumers export
            // their C `main`).
            if view == View::LowIr
                && executable
                && !crate::lower::no_main(k, &expanded.state.config)
            {
                let session = expanded.state.config.session.as_ref();
                let name = session.map_or("main", |session| session.entry());
                let found = crate::lower::entry(
                    k,
                    name,
                    types,
                    def_ty,
                    shared.borrow().as_ref(),
                    target_features,
                )?;
                entry = Some(found);
                return Ok(found.program(k));
            }
            Ok(None)
        },
        &mut unsafe_lints,
        (
            reports_sites.then_some(&mut site_lints),
            (own_deprecated, unreachable),
        ),
        threads,
    );
    let mut linter = shared.into_inner();
    if checked.is_err()
        && let (Some(linter), Some(reporter)) = (linter.as_mut(), deprecated)
    {
        reporter.finish(linter);
    }
    (linter, checked, entry)
}

/// The checks between typing and the region checks, in the reference's
/// order: a view that does not lint reports its first unsafe error, the
/// others report the bodies' unsafety with the body lints; then a
/// library's distinctness from its graph, an executable's `const fn`
/// bodies, the pattern view's unreachable arms and the semantic views'
/// impl method lifetime contracts.
pub(super) fn between(
    expanded: &Expanded,
    typed: &mut Typed,
    (mut linter, deprecations): (Option<&mut Linter<'_>>, Option<&Deprecations>),
    view: View,
    library: Option<(&str, &str)>,
) -> Compiled<()> {
    let k = &expanded.krate;
    if linter.is_none() {
        let mut queue = typed.unsafety.queue(&typed.functions, &typed.initializers);
        queue
            .through(u32::MAX, &mut |_, _| Ok(()), |e| *e)
            .map_err(|e| report::located(expanded, (e.file, e.offset, e.message)))?;
    }
    // A library is distinct from every crate of its graph (rustc's
    // E0519).
    if let Some((name, disambiguator)) = library
        && (k.imported.graph.crates.iter())
            .any(|c| c.name == name && c.disambiguator == disambiguator)
    {
        let error = (0, 0, SELF_DEPENDENCY);
        return Err(after_lints(expanded, linter.as_deref_mut(), typed, error));
    }
    // An executable's `const fn` bodies are const-checked after the typed
    // initializers.
    if view.is_program()
        && let Err(e) = types::check_const_fns(k, typed, &expanded.state)
    {
        let error = (e.file, e.offset, e.message);
        return Err(after_lints(expanded, linter.as_deref_mut(), typed, error));
    }
    if let Some(linter) = linter.as_deref_mut() {
        lints::deprecated::check(linter, typed, deprecations)
            .map_err(|error| report::lint(expanded, error))?;
        lints::packed::check(linter, typed).map_err(|error| report::lint(expanded, error))?;
        lints::uninhabited::check(linter, typed).map_err(|error| report::lint(expanded, error))?;
        lints::explicitlinkage::check(linter, typed)
            .map_err(|error| report::lint(expanded, error))?;
        lints::runtimesymbols::check(linter, typed)
            .map_err(|error| report::lint(expanded, error))?;
        lints::variantnames::check(linter, typed).map_err(|error| report::lint(expanded, error))?;
    }
    if view == View::Patterns {
        let mut linter = Linter::new(expanded);
        lints::patterns::check_unreachable(&mut linter, typed)
            .map_err(|error| report::lint(expanded, error))?;
    }
    if view.is_semantic() {
        if let Err(e) = regions::check_contracts(k, typed) {
            let error = (e.file, e.offset, e.message);
            return Err(after_lints(expanded, linter, typed, error));
        }
        typed.release_contracts();
    }
    Ok(())
}

/// Checks the lifetimes of the crate's bodies (for a `checked` program's or
/// the loans view's), and states those of the hidden types where `published`
/// signatures name them. A use that needs something of a hidden type's
/// lifetimes, which this check chooses, has the bodies checked again.
pub(super) fn lifetimes(
    k: &Crate,
    (typed, held): (&mut Typed, Option<&mut types::witness::Held<'_>>),
    (checked, threads): (bool, Threads),
    published: bool,
) -> TResult<(Retained, Vec<regions::Unmet>)> {
    let (mut facts, mut failing) = regions::check_retained(k, typed, checked, threads)?;
    let asking = held.filter(|held| failing.is_empty() && held.asks_lifetimes());
    if failing.is_empty() && (published || asking.is_some()) {
        facts.state_hidden(typed);
    }
    if asking.is_some_and(|held| held.settle(typed)) {
        (facts, failing) = regions::check_retained(k, typed, checked, threads)?;
        if failing.is_empty() && published {
            facts.state_hidden(typed);
        }
    }
    Ok((facts, failing))
}

/// Reports `error`, of a check that follows the body lints, after those
/// lints, or the first error among them: rustc lints body by body before
/// its `const fn`, contract and region checks.
pub(super) fn after_lints(
    expanded: &Expanded,
    linter: Option<&mut Linter<'_>>,
    typed: &Typed,
    error: (u32, u32, &'static str),
) -> Stopped {
    if let Some(linter) = linter
        && let Err(error) = lints::staticrefs::check_body_lints(linter, typed)
    {
        return report::lint(expanded, error);
    }
    report::located(expanded, error)
}

/// The region facts of the crate's bodies and the lifetimes that fail.
pub(super) type RegionFacts<'a> = (
    Option<&'a mut regions::facts::Retained>,
    &'a [regions::Unmet],
);

/// Reports the first error of the crate's bodies in the order the borrow
/// checks go, given one that some check met ([`loans::first_error`]).
#[cold]
pub(super) fn first_error(
    expanded: &Expanded,
    linter: Option<&mut Linter<'_>>,
    (typed, built, view): (&mut Typed, Option<&mut bodies::Bodies>, View),
    ((retained, unmet), mut plan): (RegionFacts<'_>, Option<Plan>),
    error: TypeError,
) -> Stopped {
    let k = &expanded.krate;
    let drops = linter.as_deref();
    let drops = drops.map(sysroot::stability::const_drops);
    let mut first = None;
    if let (Some(built), Some(retained), Some(Ok(drops))) = (built, retained, drops) {
        let program = view.is_program();
        if program
            && plan.is_none()
            && crate::monomorphization::reveal_crate(k, typed, built, &[]).is_ok()
        {
            plan = crate::drops::plan_crate(k, typed, built, Some(retained)).ok();
        }
        if plan.is_some() || !program {
            let facts = (retained, unmet);
            first = loans::first_error(k, typed, built, facts, plan.as_ref(), &drops);
        }
    }
    let error = first.unwrap_or(error);
    match unmet.is_empty() {
        true => report::typing(expanded, &error),
        false => {
            let error = (error.file, error.offset, error.message);
            after_lints(expanded, linter, typed, error)
        }
    }
}

/// An error of [`check_bodies`].
pub(super) enum CheckError {
    Lint(LintError),
    /// One a borrow check met, which another body's may come before.
    Borrow(TypeError),
}

impl From<LintError> for CheckError {
    fn from(error: LintError) -> CheckError {
        CheckError::Lint(error)
    }
}

/// The body lints, with the ownership check of an executable or an
/// ownership view between the lint scopes' attribute contracts (rustc's
/// `check_mod_attrs`) and the discarded-value lints (rustc's late lint
/// pass, which an earlier error skips, warnings included). The view
/// retains each checked body's facts in `inspection`.
pub(super) fn check_bodies(
    (view, threads, compiles): (View, Threads, lints::knownpanics::Compiles),
    linter: &mut Linter<'_>,
    typed: &Typed,
    built: &bodies::Bodies,
    lints: &lints::discard::BodyLints,
    inspection: Option<&mut crate::ownership::Inspection>,
) -> Result<(), CheckError> {
    let scoped = linter.scope_levels(&lints.scopes)?;
    lints::staticrefs::check_body_lints(linter, typed)?;
    if matches!(
        view,
        View::LowIr | View::Constants | View::Ownership | View::Loans
    ) {
        let drops = sysroot::stability::const_drops(linter)?;
        let mutables = lints::unusedmut::asks(linter).then(Default::default);
        let gathers = (inspection, mutables.as_ref());
        let checked =
            crate::ownership::check_bodies((linter.k, typed, built), gathers, &drops, threads);
        checked.map_err(|e| CheckError::Borrow(TypeError::new(e.file, e.offset, e.message)))?;
        if let Some(mutables) = mutables {
            let mutables = mutables
                .into_inner()
                .unwrap_or_else(PoisonError::into_inner);
            lints::unusedmut::check(linter, mutables)?;
        }
    }
    lints::knownpanics::check(linter, typed, built, compiles)?;
    lints::discard::check_discards(linter, typed, lints, &scoped)?;
    lints::underscore::check(linter, typed, &lints.unbound, &scoped)?;
    lints::staticrefs::check_call_lints(linter, typed)?;
    lints::deadcode::check(linter, typed)?;
    // Bodies that wait for constants may still meet an expectation.
    if linter.doubtful.is_empty() {
        linter.report_expectations()?;
    }
    Ok(())
}

/// How a view's bodies hold their inline constants and the calls that may
/// unwind; with `published`, of a crate whose metadata is written.
pub(super) fn body_forms(
    view: View,
    expanded: &Expanded,
    published: bool,
) -> (bodies::Outline, bodies::Edges) {
    let k = &expanded.krate;
    // A LowIR program reads its inline constants as constants of their
    // own, as does a crate compiled apart (whose artifact publishes
    // them), but not another importing crate or library, whose
    // templates keep them in place; a source core without guests only
    // its assembly `const` operands (the reference's immediates).
    let alone = k.imported.start == k.imported.end && !published;
    let outline = match view == View::LowIr && (alone || k.separate()) {
        false => bodies::Outline::None,
        true if k.no_core && !k.separate() && k.guests.is_empty() => bodies::Outline::Assembly,
        true => bodies::Outline::All,
    };
    // A LowIR program's calls that may unwind end in unwind edges.
    let edges = match (view, expanded.state.config.unwind) {
        (View::LowIr, true) => bodies::Edges::Unwind,
        (View::LowIr, false) => bodies::Edges::Abort,
        _ => bodies::Edges::None,
    };
    (outline, edges)
}

/// A lint error as a typing error: a lint message is static but for
/// attribute errors, after which the process ends.
fn static_type_error(error: LintError) -> TypeError {
    let message = match error.message {
        std::borrow::Cow::Borrowed(message) => message,
        std::borrow::Cow::Owned(message) => &*Box::leak(message.into_boxed_str()),
    };
    TypeError::new(error.file, error.offset, message)
}
