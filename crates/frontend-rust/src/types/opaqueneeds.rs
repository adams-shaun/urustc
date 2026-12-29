//! What an auto trait of an opaque type requires of its lifetimes.
//!
//! `f(&x)` of `fn f<'a>(x: &'a u8) -> impl Sized` is `Send` when its hidden
//! type is, under the lifetimes that the use gives `f` (rustc's
//! `type_of(opaque)`, instantiated): with `unsafe impl Send for
//! Q<'static>`, a hidden `Q<'a>` makes `x` borrowed for `'static`. Type
//! checking records a hidden type without its lifetimes, and the region
//! check of the defining body chooses them ([`crate::regions::published`]).
//! Only an async function's future names its parameters' from the start.
//!
//! So a use's recorded proof notes that the opaque type must meet the trait
//! ([`RNode::Meets`]). Once every body is typed, the noted proofs are
//! recorded again, with regions that nothing else has for the lifetimes that
//! are not known. Most need nothing of them, which is the end of it. For the
//! others the crate's bodies are region checked, the chosen lifetimes are
//! stated, each use's proof is recorded once more with them, and the bodies
//! are checked with what it needs ([`Held::settle`]).
//!
//! [`Held::settle`]: super::witness::Held::settle

use super::declregions::RNode;
use super::quantified::visit_regions;
use super::regionfold::fold_regions;
use super::traits::MethodContract;
use super::ty::{Region, Subst, TyId, TyKind};
use super::witness::{Declared, Labels};
use super::{Cx, Predicate, Subject, Typed};
use crate::names::{FxSet, NONE};
use crate::regions::rty;
use crate::syntax::NodeId;

/// The first of the regions of hidden types whose lifetimes are not known,
/// past every other variable of a recorded proof.
const UNKNOWN: u32 = 3 << 28;

/// The first existential of the proofs recorded again, past those that the
/// needs kept beside theirs may name.
const RENEWED: u32 = 1 << 27;

/// Where a proof's needs are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// [`Typed::use_needs`].
    Use(u64),
    /// [`Typed::object_needs`].
    Object(u64),
    /// [`Typed::hidden_needs`].
    Hidden(u32),
    /// [`Typed::capture_needs`].
    Captured(u32, u32),
}

/// Kept needs that name an opaque type, and the body whose assumptions
/// prove them.
#[derive(Clone, Copy, Debug)]
pub struct OpaqueUse {
    place: Place,
    body: u32,
}

/// An impl method's promise that a trait result's bound makes.
#[derive(Clone, Copy, Debug)]
pub struct Promise {
    /// The method's contract among [`super::traits::Traits::contracts`].
    contract: usize,
    /// The implementation's type, the auto trait and the method.
    pub goal: (TyId, u32, u32),
    /// Whether it needs something of lifetimes that are not known.
    asks: bool,
}

type Need = (RNode, RNode, u8);

/// Adds the outlives predicates that the recorded `needs` state to `out`.
pub(super) fn required(needs: &[super::declregions::Need], out: &mut Vec<Predicate>) {
    for n in &*super::declregions::chained(needs) {
        let RNode::Region(bound) = n.short else {
            continue;
        };
        let subject = match n.long {
            RNode::Region(r) => Subject::Region(r),
            RNode::Param(t) => Subject::Type(t),
            RNode::Held(_) | RNode::Meets(_) => continue,
        };
        if n.long != n.short {
            out.push(Predicate { subject, bound });
        }
    }
}

impl Cx<'_> {
    /// Whether proofs record what they need of a use's lifetimes.
    pub(super) fn records_lifetimes(&self) -> bool {
        self.proofs.use_site && self.proofs.needs.is_some() && !self.semantics
    }

    /// Notes, while a proof is recorded, that opaque type `app` must meet
    /// trait `def` with its lifetimes.
    pub(super) fn need_lifetimes(&mut self, def: u32, app: TyId) {
        if self.records_lifetimes() && self.proofs.unknown.is_none() {
            self.need(RNode::Held(app), RNode::Meets(def));
            self.proofs.asked_opaque = true;
        }
    }

    /// Keeps where the needs just recorded for `body` are, if one is of an
    /// opaque type.
    pub(super) fn note_opaques(&mut self, place: Place, body: u32) {
        if std::mem::take(&mut self.proofs.asked_opaque) {
            self.closure_owed.opaques.push(OpaqueUse { place, body });
        }
    }

    /// The hidden type of opaque application `app` in a recorded proof of
    /// trait `def`: with its lifetimes under the application's where they
    /// are known, else `hidden`, its form without them.
    pub(super) fn hidden_lifetimes(&mut self, def: u32, app: TyId, hidden: TyId) -> TyId {
        if let Some(known) = self.known_hidden(app) {
            if self.out.types.unstated_closure(known) {
                self.need_lifetimes(def, app);
            }
            return known;
        }
        self.need_lifetimes(def, app);
        let Some(mut next) = self.proofs.unknown else {
            return hidden;
        };
        let out = &mut self.out;
        let mut labels = Labels {
            declared: Some(Declared {
                generics: &out.generics,
                closures: &out.closures.recs,
            }),
            label: |r: Region| match r {
                Region::STATIC => {
                    next += 1;
                    Region::var(next - 1)
                }
                _ => r,
            },
        };
        let hidden = fold_regions(&mut out.types, hidden, 0, &mut labels);
        self.proofs.unknown = Some(next);
        hidden
    }

    /// The hidden type of opaque application `app` under its lifetimes, if
    /// they are known.
    fn known_hidden(&mut self, app: TyId) -> Option<TyId> {
        let TyKind::Opaque { id, args, targs } = self.out.types.kind(app) else {
            return None;
        };
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        let decl = &self.out.opaques.decls[id as usize];
        let future = (self.out.async_fns.get(&decl.owner))
            .filter(|f| f.opaque == id && f.closure != NONE)
            .map(|f| f.closure);
        let (Some(closure), true) = (future, decl.source.0 != NONE) else {
            let own = decl.hidden;
            // One's environment is stated once every body is typed.
            if self.out.types.unstated_closure(own) {
                return None;
            }
            // Nor is an aggregate that its literal names without lifetimes.
            if !self.out.opaques.regional.contains_key(&id) {
                let out = &mut self.out;
                let mut labels = Labels {
                    declared: Some(Declared {
                        generics: &out.generics,
                        closures: &out.closures.recs,
                    }),
                    label: |r: Region| r,
                };
                if fold_regions(&mut out.types, own, 0, &mut labels) != own {
                    return None;
                }
            }
            let known = (self.out.opaques).applied(&mut self.out.types, app, &items, true);
            return known.filter(|&t| t != NONE);
        };
        let (own, hidden) = (decl.app, decl.hidden);
        let types = &mut self.out.types;
        let TyKind::Closure { targs, .. } = types.kind(hidden) else {
            return None;
        };
        let mut regions = Vec::new();
        rty::visit_env(types, closure, &mut |r| regions.push(r.raw()));
        let future = TyKind::Closure {
            id: closure,
            args: types.intern_list(&regions),
            targs,
        };
        let future = types.intern(future);
        let regions = super::opaque::opaque_regions(types, own, args);
        let s = Subst {
            regions: regions.as_deref(),
            types: &items,
        };
        Some(types.subst(future, s))
    }

    /// The implementation that trait result application `app` selects
    /// ([`Typed::select_trait_result`]), in a recorded proof under the
    /// application's lifetimes where it names no other.
    pub(super) fn select_result(&mut self, app: TyId) -> Option<Option<TyId>> {
        let kept = self
            .records_lifetimes()
            .then(|| self.keep_trait_result(app));
        match kept.flatten() {
            Some(found) => Some(Some(found)),
            None => self.out.select_trait_result(app),
        }
    }

    /// Notes that the implementation of a trait result by impl method `own`,
    /// whose contract is recorded next, must meet auto trait `def` as `goal`
    /// says, when an opaque type hides what it is.
    pub(super) fn promise_opaque(&mut self, own: u32, def: u32, goal: &[TyId]) {
        if let &[ty] = goal
            && self.out.types.has_opaques(ty)
            && self.out.traits.is_auto(def)
        {
            self.closure_owed.promises.push(Promise {
                contract: self.out.traits.contracts.len(),
                goal: (ty, def, own),
                asks: false,
            });
        }
    }

    /// Whether a promise was noted for the contract recorded next.
    pub(super) fn promises_opaque(&self) -> bool {
        let next = self.out.traits.contracts.len();
        (self.closure_owed.promises.last()).is_some_and(|p| p.contract == next)
    }

    /// Forgets the checked method contracts that no promise is about.
    pub(super) fn keep_promised(&mut self) {
        let contracts = std::mem::take(&mut self.out.traits.contracts);
        for (at, contract) in contracts.into_iter().enumerate() {
            let kept = self.out.traits.contracts.len();
            let promises = self.closure_owed.promises.iter_mut();
            let mut promised = false;
            for promise in promises.filter(|p| p.contract == at) {
                promise.contract = kept;
                promised = true;
            }
            if promised {
                (self.out.traits.contracts).push(MethodContract {
                    met: true,
                    ..contract
                });
            }
        }
    }

    /// Requires `needs` of the method contract of `promise`.
    fn require_promised(&mut self, promise: Promise, needs: Vec<Need>) {
        let needs: Vec<super::declregions::Need> = (needs.into_iter())
            .map(|(long, short, _)| super::declregions::Need {
                long,
                short,
                file: 0,
                node: 0,
                message: "",
                deferred: false,
            })
            .collect();
        if let Some(contract) = self.out.traits.contracts.get_mut(promise.contract) {
            contract.met &= needs.is_empty();
            required(&needs, &mut contract.requirements);
        }
    }

    /// Settles, once every body is typed, the noted uses whose proofs need
    /// nothing of lifetimes that are not known, and keeps the others.
    pub(super) fn sift_opaques(&mut self) {
        for promise in std::mem::take(&mut self.closure_owed.promises) {
            let waits = self.closure_owed.waits;
            let known = self.known_needs(promise.goal);
            let asks = known.is_none();
            self.require_promised(promise, known.unwrap_or_default());
            // A generated body's suspensions hold what is not stated yet.
            if asks || self.closure_owed.waits != waits {
                self.closure_owed.promises.push(Promise { asks, ..promise });
            }
        }
        let noted = std::mem::take(&mut self.closure_owed.opaques);
        let mut settled: FxSet<(TyId, u32, u32)> = FxSet::default();
        for at in noted {
            let mut kept = false;
            let mut needs = Vec::new();
            for need in self.out.needs_at(at.place) {
                let goal = self.out.opaque_goal(need.0, need.1);
                let Some(goal) = goal.map(|(t, def)| (t, def, at.body)) else {
                    needs.push(need);
                    continue;
                };
                if settled.contains(&goal) {
                    continue;
                }
                match self.known_needs(goal) {
                    Some(known) => {
                        if known.is_empty() {
                            settled.insert(goal);
                        }
                        needs.extend(known);
                    }
                    None => {
                        needs.push(need);
                        kept = true;
                    }
                }
            }
            self.out.set_needs(at.place, needs);
            if kept {
                self.closure_owed.opaques.push(at);
            }
        }
    }

    /// What the proof of `goal` ([`Cx::opaque_needs`]) needs, `None` when it
    /// needs something of regions that a hidden type names and that are not
    /// known.
    fn known_needs(&mut self, goal: (TyId, u32, u32)) -> Option<Vec<Need>> {
        let mark = self.out.types.mark();
        self.proofs.unknown = Some(UNKNOWN);
        let needs = self.opaque_needs(goal);
        self.proofs.unknown = None;
        let types = &self.out.types;
        let unknown = |r: Region| r.as_var().is_some_and(|n| n >= UNKNOWN);
        let names = |n: RNode| match n {
            RNode::Region(r) => unknown(r),
            RNode::Param(t) | RNode::Held(t) => {
                visit_regions(types, &[(t, 0)], false, false, &mut |r, _| unknown(r))
            }
            RNode::Meets(_) => false,
        };
        let asks = needs.iter().any(|&(a, b, _)| names(a) || names(b));
        match asks {
            true => self.out.types.rollback(mark),
            false => self.forget_unnamed(mark, needs.iter().map(|n| n.0)),
        }
        (!asks).then_some(needs)
    }

    /// What the proof that opaque type `t` meets trait `def` in `body`
    /// needs.
    fn opaque_needs(&mut self, (t, def, body): (TyId, u32, u32)) -> Vec<Need> {
        let source = self.k.defs[body as usize];
        let (file, node) = (source.file, NodeId::from_index(source.node));
        self.out.records.enter_body(body);
        let env = self.assumptions(body);
        let concrete = std::mem::replace(&mut self.out.concrete_outputs, true);
        let needs = self.recorded_needs((file, node), |cx| {
            cx.goal_needs(&env, (def, &[t], &[]), (file, node));
        });
        self.out.concrete_outputs = concrete;
        self.out.records.enter_body(NONE);
        needs
    }

    /// Records the kept uses' proofs again, now that the hidden types'
    /// lifetimes are known. Returns whether one needs something of regions.
    pub(super) fn renew_opaques(&mut self) -> bool {
        self.proofs.existentials = RENEWED;
        let mut changed = false;
        for at in std::mem::take(&mut self.closure_owed.opaques) {
            let mut renewed = Vec::new();
            for need in self.out.needs_at(at.place) {
                match self.out.opaque_goal(need.0, need.1) {
                    Some((t, def)) => {
                        let needs = self.opaque_needs((t, def, at.body));
                        changed |= !needs.is_empty();
                        renewed.extend(needs);
                    }
                    None => renewed.push(need),
                }
            }
            self.out.set_needs(at.place, renewed);
        }
        for at in 0..self.closure_owed.promises.len() {
            let promise = self.closure_owed.promises[at];
            if promise.asks {
                let needs = self.opaque_needs(promise.goal);
                changed |= !needs.is_empty();
                self.require_promised(promise, needs);
            }
        }
        changed
    }

    /// Whether uses or promises need something of lifetimes that the region
    /// check chooses.
    pub(super) fn asks_opaques(&self) -> bool {
        !self.closure_owed.opaques.is_empty() || self.closure_owed.promises.iter().any(|p| p.asks)
    }
}

impl Typed {
    /// The type and trait of need `long`, `short` when it is of an opaque
    /// type.
    fn opaque_goal(&self, long: RNode, short: RNode) -> Option<(TyId, u32)> {
        match (long, short) {
            (RNode::Held(t), RNode::Meets(def)) => {
                matches!(self.types.kind(t), TyKind::Opaque { .. }).then_some((t, def))
            }
            _ => None,
        }
    }

    /// The needs kept at `place`.
    fn needs_at(&self, place: Place) -> Vec<Need> {
        let found = match place {
            Place::Use(key) => self.use_needs.get(&key),
            Place::Object(key) => self.object_needs.get(&key).map(|n| &n.needs),
            Place::Captured(id, def) => self.capture_needs.get(&(id, def)).map(|n| &n.needs),
            Place::Hidden(id) => {
                let needs = self.hidden_needs.get(&id).into_iter().flat_map(|n| &n.1);
                return needs.map(|&(long, short)| (long, short, 0)).collect();
            }
        };
        found.cloned().unwrap_or_default()
    }

    /// Replaces the needs kept at `place`.
    fn set_needs(&mut self, place: Place, needs: Vec<Need>) {
        let kept = match place {
            Place::Use(key) => self.use_needs.get_mut(&key),
            Place::Object(key) => self.object_needs.get_mut(&key).map(|n| &mut n.needs),
            Place::Captured(id, def) => {
                (self.capture_needs.get_mut(&(id, def))).map(|n| &mut n.needs)
            }
            Place::Hidden(id) => {
                if let Some(kept) = self.hidden_needs.get_mut(&id) {
                    kept.1 = needs
                        .into_iter()
                        .map(|(long, short, _)| (long, short))
                        .collect();
                }
                return;
            }
        };
        if let Some(kept) = kept {
            *kept = needs;
        }
    }
}
