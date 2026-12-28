//! Which lifetimes a live value of an opaque or associated type keeps
//! live.
//!
//! What the type stands for is not known, only that it outlives its
//! bounds. Under one bound `'a`, all it holds outlives `'a`: `'a` alone
//! keeps that. Under `'static` it holds nothing. Under several bounds it
//! holds the arguments that outlive each of them, and `impl Copy + 'a +
//! 'b` neither. This last says nothing of its type arguments: `impl Copy +
//! 'a + 'b` made of `T` may hold `T::Out: 'a + 'b` for `T = &'q u8`, and
//! nothing states that `'q` outlives either bound. rustc 1.101 lets go of
//! `'q` there (issue 163886, a use after free); here every argument stays
//! live when a type argument names a lifetime.

use super::graph::STATIC;
use super::open::Match;
use super::rty::{self, RTy, RTypes};
use super::{AdtDecl, Rx};
use crate::names::FxMap;
use crate::types::opaque::Opaque;
use crate::types::quantified::{is_local, local_slot};
use crate::types::traits::{TraitPred, TraitRef};
use crate::types::ty::{List, Region, TyId, TyKind};
use crate::types::{Predicate, Subject, Typed};

/// The bounds of a declaration as positions among its lifetime arguments,
/// `None` for `'static`.
pub type Bounds = Vec<Option<u32>>;

/// The lifetime arguments a value keeps live, of a declaration with
/// bounds.
#[derive(Clone, Debug, Default)]
pub struct Alive {
    pub args: Vec<u32>,
    /// Whether that is so only when no type argument names a lifetime.
    untyped: bool,
}

impl Alive {
    /// What `bounds` leave live, where `longer` pairs the arguments known
    /// to outlive others; `None` for every argument.
    fn new(bounds: &Bounds, longer: impl FnOnce() -> Option<Vec<(u32, u32)>>) -> Option<Alive> {
        let &first = bounds.first()?;
        if bounds.contains(&None) {
            return Some(Alive::default());
        }
        if bounds.iter().all(|&b| b == first) {
            let args = first.into_iter().collect();
            return Some(Alive {
                args,
                untyped: false,
            });
        }
        let longer = longer()?;
        let mut args: Option<Vec<u32>> = None;
        for &bound in bounds.iter().flatten() {
            let mut outliving = vec![bound];
            let mut at = 0;
            while let Some(&short) = outliving.get(at) {
                at += 1;
                for &(long, _) in longer.iter().filter(|p| p.1 == short) {
                    if !outliving.contains(&long) {
                        outliving.push(long);
                    }
                }
            }
            match &mut args {
                Some(args) => args.retain(|a| outliving.contains(a)),
                None => args = Some(outliving),
            }
        }
        let args = args.unwrap_or_default();
        Some(Alive {
            args,
            untyped: true,
        })
    }
}

/// What keeps a value of an opaque or associated type live.
pub(super) enum Kept {
    /// These of its lifetime arguments.
    Args(Vec<Region>),
    /// Every argument, those of its type arguments too.
    All,
}

impl RTypes {
    /// What a value of `ty` keeps live. `clauses` are the body's
    /// assumptions of associated types for every lifetime (`for<'a>
    /// T::Out<'a>: 'static`). One bound is enough: all the value holds
    /// outlives it.
    pub(super) fn kept(&self, ty: RTy, clauses: &[Clause]) -> Kept {
        let (declared, args, targs) = match self.t.kind(ty) {
            TyKind::Opaque { id, args, targs } => {
                let declared = self.opaque_alive.get(id as usize);
                (declared.and_then(Option::as_ref), args, targs)
            }
            TyKind::Projection {
                def, args, targs, ..
            } => (self.assoc_alive.get(&def), args, targs),
            _ => return Kept::All,
        };
        let typed = || self.t.list(targs).iter().any(|&t| self.t.has_regions(t));
        if let Some(alive) = declared
            && (!alive.untyped || !typed())
        {
            let args = self.t.list(args);
            let kept = alive.args.iter().map(|&k| args[k as usize]);
            return Kept::Args(kept.map(Region::from_raw).collect());
        }
        for &(subject, bound) in clauses {
            let mut met = Match::default();
            if self.agree(subject, ty, 0, &mut met)
                && let Some(way) = met.way(bound)
                && way.equal.is_empty()
            {
                let kept = (way.bound != STATIC).then(|| rty::region(way.bound));
                return Kept::Args(kept.into_iter().collect());
            }
        }
        Kept::All
    }
}

/// An assumption `subject: bound` of an associated type.
pub type Clause = (RTy, Region);

impl Rx<'_> {
    /// The assumptions of the body that say what a value keeps live: those
    /// for every lifetime. (One of a type the function names holds of its
    /// own lifetimes, which outlive the body.)
    pub(super) fn live_clauses(&self) -> Vec<Clause> {
        let quantified = |&&(subject, _): &&Clause| {
            let mut own = false;
            (self.rt).visit(subject, 0, &mut |r, depth| {
                own |= local_slot(r, depth).is_some();
            });
            own
        };
        self.proj_env.iter().filter(quantified).copied().collect()
    }
}

/// A region over a declaration's lifetimes under `space`, the arguments it
/// is given.
pub(super) fn under(r: Region, space: &[Option<Region>]) -> Option<Region> {
    match r.as_bound() {
        Some((0, k)) => space.get(k as usize).copied().flatten(),
        Some(_) => is_local(r).then_some(r),
        None => (r == Region::STATIC).then_some(r),
    }
}

/// What a bound says of the values of its type: they outlive every lifetime
/// if they outlive a `for<..>` one. (The bounds a declaration states prove
/// no `'static` this way, as in rustc. Those the environment has do.)
pub(super) fn every(bound: Region) -> Region {
    match is_local(bound) {
        true => Region::STATIC,
        false => bound,
    }
}

/// Gives `f` the bounds on `Self` of trait `def` applied to `args`, and
/// those of its supertraits (`trait Forever: 'static`). One of a `for<..>`
/// lifetime (`for<'a> Outlives<'a>`, a `trait Outlives<'a>: 'a`) stays one:
/// see [`every`].
pub(super) fn trait_bounds(
    typed: &Typed,
    def: u32,
    args: Vec<Option<Region>>,
    f: &mut dyn FnMut(Region),
) {
    let traits = &typed.traits;
    if traits.self_outlives.is_empty() {
        return;
    }
    let mut work = vec![(def, args)];
    let mut seen: Vec<u32> = Vec::new();
    while let Some((t, args)) = work.pop() {
        if seen.contains(&t) {
            continue;
        }
        seen.push(t);
        for &r in traits.self_outlives.get(&t).map_or(&[][..], Vec::as_slice) {
            if let Some(r) = under(r, &args) {
                f(r);
            }
        }
        for p in traits.supers_of(t) {
            let inner = typed.types.list(p.tref.args).iter();
            let inner = inner.map(|&raw| under(Region::from_raw(raw), &args));
            work.push((p.tref.def, inner.collect()));
        }
    }
}

/// Each opaque declaration's lifetime bounds ([`stated_bounds`]).
pub fn opaque_bounds(typed: &Typed) -> Vec<Bounds> {
    let decls = typed.opaques.decls.iter();
    decls.map(|d| stated_bounds(typed, d, |r| r)).collect()
}

/// The lifetime bounds of opaque declaration `d` as capture positions: its
/// own (`impl Copy + 'a`) and, through its trait bounds and their
/// supertraits, their bounds on `Self` (rustc's elaborated item bounds),
/// each as `read`. A bound naming no capture is dropped (the fallback, every
/// capture, is the conservative one).
fn stated_bounds(typed: &Typed, d: &Opaque, read: fn(Region) -> Region) -> Bounds {
    let TyKind::Opaque { args, .. } = typed.types.kind(d.app) else {
        return Vec::new();
    };
    let captures = typed.types.list(args);
    let at = |r: Region| match read(r) {
        Region::STATIC => Some(None),
        r => {
            let capture = captures.iter().position(|&c| c == r.raw());
            capture.map(|k| Some(k as u32))
        }
    };
    let mut bounds: Bounds = d.outlives.iter().filter_map(|&r| at(r)).collect();
    let own = |t: &&TraitRef| typed.types.list(t.targs).first() == Some(&d.app);
    for t in d.refs.iter().filter(own) {
        let args = typed.types.list(t.args).iter();
        let args = args.map(|&raw| Some(Region::from_raw(raw))).collect();
        trait_bounds(typed, t.def, args, &mut |r| bounds.extend(at(r)));
    }
    bounds
}

/// The bounds of associated type `def` of trait `owner` whose arguments
/// are `space`: those it is declared with, then those its trait's
/// where-clauses give it. The first can be of `for<..>` lifetimes
/// ([`every`]).
pub(super) fn declared_bounds(
    typed: &Typed,
    (def, owner): (u32, u32),
    space: &[Option<Region>],
) -> [Vec<Region>; 2] {
    let traits = &typed.traits;
    let own = |of: &FxMap<u32, Vec<Region>>| -> Vec<Region> {
        let stated = of.get(&def).map_or(&[][..], Vec::as_slice);
        stated.iter().filter_map(|&r| under(r, space)).collect()
    };
    let mut out = [
        own(&traits.assoc_outlives),
        own(&traits.assoc_where_outlives),
    ];
    if traits.self_outlives.is_empty() {
        return out;
    }
    let of_owner = traits.of_def.get(&owner);
    let self_term = of_owner.map(|&t| traits.decls[t as usize].self_term);
    // Whether a predicate's subject is `def`'s formal projection.
    let on_def = |p: &&TraitPred| {
        let subject = typed.types.list(p.tref.targs).first();
        matches!(subject.map(|&s| typed.types.kind(s)),
            Some(TyKind::Projection { def: d, targs: t, .. })
            if d == def && typed.types.list(t).first().copied() == self_term)
    };
    let read: [fn(Region) -> Region; 2] = [|r| r, every];
    for ((of, out), read) in [def, owner].into_iter().zip(&mut out).zip(read) {
        for p in traits.preds_of(of).iter().filter(on_def) {
            let args = typed.types.list(p.tref.args).iter();
            let args = args.map(|&raw| under(Region::from_raw(raw), space));
            trait_bounds(typed, p.tref.def, args.collect(), &mut |r| {
                out.push(read(r))
            });
        }
    }
    out
}

/// Each opaque declaration's [`Alive`], `contracts` those of the
/// aggregates.
pub fn opaques(typed: &Typed, contracts: &FxMap<u32, AdtDecl>) -> Vec<Option<Alive>> {
    let decls = typed.opaques.decls.iter();
    decls
        .map(|d| {
            Alive::new(&stated_bounds(typed, d, every), || {
                let TyKind::Opaque { args, .. } = typed.types.kind(d.app) else {
                    return None;
                };
                let captures = typed.types.list(args);
                let mut longer = Longer::default();
                longer.predicates(typed, typed.generics_of(d.owner).1);
                let implied = typed.implied_outlives.get(&d.owner);
                longer.predicates(typed, implied.map_or(&[][..], Vec::as_slice));
                let (inputs, result) = typed.declared_sig(d.owner)?;
                for &ty in typed.types.list(inputs).iter().chain([&result]) {
                    longer.formed((typed, contracts), ty, 0);
                }
                let header = typed.inherent_headers.get(&d.owner).copied();
                let member = typed.traits.impl_member.get(&d.owner);
                let member = member.map(|&at| typed.traits.impls[at as usize].tref.targs);
                let member = member.map_or(&[][..], |targs| typed.types.list(targs));
                for &ty in header.iter().chain(member) {
                    longer.formed((typed, contracts), ty, 0);
                }
                let at = |r: u32| {
                    let r = Region::bound(0, r).raw();
                    captures.iter().position(|&c| c == r).map(|k| k as u32)
                };
                // (Through one that is not captured, too.)
                Some(longer.closed(at))
            })
        })
        .collect()
}

/// What a value of associated type `def` keeps live by its declaration;
/// `None` without bounds.
pub(super) fn associated(typed: &Typed, def: u32) -> Option<Alive> {
    let traits = &typed.traits;
    let decl = &traits.decls[*traits.assoc_of.get(&def)? as usize];
    let owner = decl.def;
    let family = traits.families.get(&def);
    let count = match family {
        Some(family) => family.frame_regions(),
        None => decl.lifetimes,
    };
    let space: Vec<Option<Region>> = (0..count).map(|k| Some(Region::bound(0, k))).collect();
    let bounds = declared_bounds(typed, (def, owner), &space).concat();
    let bounds = bounds.iter().map(|&r| every(r).as_bound().map(|b| b.1));
    let bounds: Bounds = bounds.collect();
    Alive::new(&bounds, || {
        let mut longer = Longer::default();
        longer.predicates(typed, family.map_or(&[][..], |family| &family.outlives));
        longer.predicates(typed, typed.generics_of(owner).1);
        Some(longer.closed(Some))
    })
}

/// Pairs of a declaration's lifetimes, `(long, short)`, the first known to
/// outlive the second, or taken to where that is not worked out: that
/// keeps more live.
#[derive(Default)]
struct Longer(Vec<(u32, u32)>);

impl Longer {
    fn predicates(&mut self, typed: &Typed, predicates: &[Predicate]) {
        for p in predicates {
            let Some((0, short)) = p.bound.as_bound() else {
                continue;
            };
            match p.subject {
                Subject::Region(r) => {
                    let long = r.as_bound().filter(|r| r.0 == 0);
                    self.0.extend(long.map(|r| (r.1, short)));
                }
                Subject::Type(ty) => {
                    let named = named(typed, ty, 0);
                    self.0.extend(named.into_iter().map(|long| (long, short)));
                }
            }
        }
    }

    /// What `ty`, `depth` binders down in a signature, is formed under: a
    /// reference's type outlives its lifetime, and an aggregate with a
    /// contract or a trait may relate any lifetimes it is given. (An
    /// opaque type's contract is its function's.)
    fn formed(&mut self, with: (&Typed, &FxMap<u32, AdtDecl>), ty: TyId, depth: u32) {
        let (typed, contracts) = with;
        let types = &typed.types;
        if !types.has_regions(ty) {
            return;
        }
        let list = |items: List| types.list(items).to_vec();
        let items = match types.kind(ty) {
            TyKind::Reference {
                region, referent, ..
            } => {
                if let Some((d, short)) = region.as_bound()
                    && d == depth
                {
                    let within = named(typed, referent, depth);
                    self.0.extend(within.into_iter().map(|long| (long, short)));
                }
                vec![referent]
            }
            TyKind::Tuple(items) | TyKind::Opaque { targs: items, .. } => list(items),
            TyKind::Adt { def, targs, .. }
                if typed.adts.of_def.contains_key(&def) && !contracts.contains_key(&def) =>
            {
                list(targs)
            }
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. }
            | TyKind::Pointer { pointee: elem, .. } => vec![elem],
            _ => {
                let all = named(typed, ty, depth);
                for &long in &all {
                    self.0.extend(all.iter().map(|&short| (long, short)));
                }
                return;
            }
        };
        for item in items {
            self.formed(with, item, depth);
        }
    }

    /// The pairs and what follows from them, of the lifetimes that have a
    /// position `at`.
    fn closed(mut self, at: impl Fn(u32) -> Option<u32>) -> Vec<(u32, u32)> {
        self.0.sort_unstable();
        self.0.dedup();
        let mut from = 0;
        while from < self.0.len() {
            let (long, short) = self.0[from];
            for k in 0..self.0.len() {
                let (l, s) = self.0[k];
                let more = [(l == short, (long, s)), (s == long, (l, short))];
                for (follows, pair) in more {
                    if follows && !self.0.contains(&pair) {
                        self.0.push(pair);
                    }
                }
            }
            from += 1;
        }
        let pairs = self.0.iter();
        pairs.filter_map(|&(l, s)| Some((at(l)?, at(s)?))).collect()
    }
}

/// The lifetimes of the declaration that `ty`, `depth` binders down, names.
fn named(typed: &Typed, ty: TyId, depth: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut budget = u32::MAX;
    rty::visit_free(&typed.types, ty, depth, &mut budget, &mut |r| {
        if let Some((0, k)) = r.as_bound()
            && !out.contains(&k)
        {
            out.push(k);
        }
    });
    out
}
