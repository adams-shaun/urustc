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
    /// What `bounds` leave live, where `longer` gives the lifetimes known to
    /// outlive others and which of the lifetimes each argument is; `None` for
    /// every argument.
    fn new(bounds: &Bounds, longer: impl FnOnce() -> Option<(Longer, Vec<u32>)>) -> Option<Alive> {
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
        let (longer, lifetimes) = longer()?;
        let mut longs: FxMap<u32, Vec<u32>> = FxMap::default();
        for (long, short) in longer.0 {
            longs.entry(short).or_default().push(long);
        }
        let mut distinct: Vec<u32> = bounds.iter().flatten().copied().collect();
        distinct.sort_unstable();
        distinct.dedup();
        let mut args: Vec<u32> = (0..lifetimes.len() as u32).collect();
        for bound in distinct {
            // (Through a lifetime that is no argument, too.)
            let mut outliving = FxMap::default();
            let mut next = vec![lifetimes[bound as usize]];
            while let Some(short) = next.pop() {
                if outliving.insert(short, ()).is_none() {
                    next.extend(longs.get(&short).into_iter().flatten());
                }
            }
            args.retain(|&a| outliving.contains_key(&lifetimes[a as usize]));
        }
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
    /// T::Out<'a>: 'static`). One bound is enough, since all the value holds
    /// outlives it: `'static` before another, and a declared one before one
    /// assumed.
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
        let mut assumed = None;
        for &(subject, bound) in clauses {
            let mut met = Match::default();
            if self.agree(subject, ty, 0, &mut met)
                && let Some(way) = met.way(bound)
                && way.equal.is_empty()
            {
                if way.bound == STATIC {
                    return Kept::Args(Vec::new());
                }
                assumed.get_or_insert(way.bound);
            }
        }
        let typed = || self.t.list(targs).iter().any(|&t| self.t.has_regions(t));
        if let Some(alive) = declared
            && (!alive.untyped || !typed())
        {
            let args = self.t.list(args);
            let kept = alive.args.iter().map(|&k| args[k as usize]);
            return Kept::Args(kept.map(Region::from_raw).collect());
        }
        assumed.map_or(Kept::All, |bound| Kept::Args(vec![rty::region(bound)]))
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
                // (A capture that is no lifetime of the function's has a
                // number of its own.)
                let own = |(at, &raw): (u32, &u32)| match Region::from_raw(raw).as_bound() {
                    Some((0, k)) => k,
                    _ => u32::MAX - at,
                };
                Some((longer, (0..).zip(captures).map(own).collect()))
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
        Some((longer, (0..count).collect()))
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
                // Each outlives the next, and the last the first.
                let all = named(typed, ty, depth);
                let next = all.iter().cycle().skip(1);
                self.0.extend(all.iter().copied().zip(next.copied()));
                return;
            }
        };
        for item in items {
            self.formed(with, item, depth);
        }
    }
}

/// The lifetimes of the declaration that `ty`, `depth` binders down, names.
fn named(typed: &Typed, ty: TyId, depth: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut budget = u32::MAX;
    rty::visit_free(&typed.types, ty, depth, &mut budget, &mut |r| {
        out.extend(r.as_bound().filter(|r| r.0 == 0).map(|r| r.1));
    });
    out.sort_unstable();
    out.dedup();
    out
}
