//! What an object meeting one of its own traits owes: rustc's
//! `confirm_object_candidate` nests, for the goal's trait and its
//! supertraits, the trait's `Self` outlives bounds of the object (`trait A:
//! 'static`; `traits/object/issue-44454-1`) and each associated type's
//! declared bounds of the object's value for it (`dyn Setup<From = T>` with
//! `type From: Copy` copies no `T` that is not `Copy`:
//! `issue-27675-unchecked-bounds`). The type checker proves the value's
//! bounds as the goal commits ([`Body::object_member_bounds`]); the region
//! checks replay what the use's proof records
//! ([`Cx::object_outlives_needs`]).

use super::Cx;
use super::adt::IMPL_BUILTINS;
use super::body::Body;
use super::declregions::{RNode, components, components_at};
use super::generics::SIZED_BOUND;
use super::infer::T;
use super::solve::Outcome;
use super::traits::TraitRef;
use super::ty::{Region, TyId};
use crate::syntax::NodeId;

impl Cx<'_> {
    /// Trait `def` and the traits its supertrait bounds reach.
    pub(super) fn trait_closure(&self, def: u32) -> Vec<u32> {
        let mut out = vec![def];
        let mut at = 0;
        while at < out.len() {
            for p in self.out.traits.supers_of(out[at]) {
                if !out.contains(&p.tref.def) {
                    out.push(p.tref.def);
                }
            }
            at += 1;
        }
        out
    }

    /// The clauses that an object meeting trait `def` has to meet too: the
    /// trait's supertraits with their equalities (`trait T: S<A = u8>` is not
    /// met by `dyn T<A = u16>`) and the bounds that it declares for its
    /// associated types. Empty if no trait of the closure has either.
    pub(super) fn object_owes(&mut self, def: u32) -> Vec<TraitRef> {
        let known = self.proofs.object_owes.borrow().get(&def).copied();
        let owes = known.unwrap_or_else(|| {
            let closure = self.trait_closure(def);
            let owes = closure.iter().any(|&t| self.declares_values(t));
            self.proofs.object_owes.borrow_mut().insert(def, owes);
            owes
        });
        if !owes {
            return Vec::new();
        }
        let traits = &self.out.traits;
        let supers = traits.supers_of(def);
        let own = (traits.of_def.get(&def)).map_or(&[][..], |&t| &traits.decls[t as usize].assoc);
        let own = own.iter().flat_map(|&decl| traits.preds_of(decl));
        supers.chain(own).map(|p| p.tref).collect()
    }

    /// Whether trait `def` bounds an associated type by a trait, its own or,
    /// by an equality, a supertrait's.
    fn declares_values(&self, def: u32) -> bool {
        let traits = &self.out.traits;
        traits
            .supers_of(def)
            .any(|p| traits.is_equality(p.tref.def))
            || (traits.of_def.get(&def)).is_some_and(|&t| {
                let own = &traits.decls[t as usize].assoc;
                own.iter().any(|&decl| !traits.preds_of(decl).is_empty())
            })
    }

    /// The values object `ty` has for the associated types of the traits
    /// `closure`: the declaration, its trait's application (`Self` the
    /// object) and the value.
    fn object_values(&mut self, ty: TyId, closure: &[u32]) -> Vec<(u32, TraitRef, TyId)> {
        let refs = self.out.object_refs(ty);
        let mut out = Vec::new();
        for r in refs.iter() {
            let Some(&owner) = self.out.traits.assoc_of.get(&r.def) else {
                continue;
            };
            if !closure.contains(&self.out.traits.decls[owner as usize].def) {
                continue;
            }
            let items = self.out.types.list(r.targs).to_vec();
            let Some((&value, app)) = items.split_last() else {
                continue;
            };
            let targs = self.out.types.intern_list(app);
            let app = TraitRef {
                def: self.out.traits.decls[owner as usize].def,
                args: r.args,
                targs,
            };
            out.push((r.def, app, value));
        }
        out
    }

    /// Records what object `ty` meeting trait `def` under its lifetime
    /// arguments `regions` needs of regions: the object outlives each
    /// `Self` bound of the trait and its supertraits, and its value for
    /// an associated type of theirs each lifetime bound of that type's
    /// declaration (`type F: 'static`).
    pub(super) fn object_outlives_needs(&mut self, def: u32, ty: TyId, regions: &[Region]) {
        let space = regions.iter().map(|&r| Some(r)).collect();
        let bounds = self.supertrait_self_outlives(vec![(def, space)]);
        let mut pairs = Vec::new();
        for r in bounds {
            components(&self.out.types, ty, 0, RNode::Region(r), &mut pairs);
        }
        if !self.out.traits.assoc_outlives.is_empty() {
            let closure = self.trait_closure(def);
            for (decl, app, value) in self.object_values(ty, &closure) {
                let Some(bounds) = self.out.traits.assoc_outlives.get(&decl).cloned() else {
                    continue;
                };
                let space = self.instantiate_regions(app.args, None);
                for b in bounds {
                    let b = match b.as_bound() {
                        Some((0, k)) => match space.get(k as usize) {
                            Some(&r) => r,
                            None => continue,
                        },
                        Some(_) => continue,
                        None => b,
                    };
                    components(&self.out.types, value, 0, RNode::Region(b), &mut pairs);
                }
            }
        }
        for (long, short) in pairs {
            self.need(long, short);
        }
    }

    /// Records the outlives pairs `pairs` that taking an implementation
    /// needs, as its own at a use without other blame.
    pub(super) fn impl_outlives_needs(&mut self, env: &[TraitRef], pairs: Vec<(RNode, RNode)>) {
        let pairs = match self.proofs.use_site || self.proofs.annotation {
            true => self.use_pairs(env, pairs),
            false => pairs,
        };
        let site = self.proofs.site;
        if self.proofs.use_site && site.2.is_empty() || self.proofs.annotation {
            self.proofs.site.2 = super::declregions::IMPL_OUTLIVES;
        }
        for (long, short) in pairs {
            self.need(long, short);
        }
        self.proofs.site = site;
    }

    /// Records what an implementation of trait `def` for goal `goal` under
    /// its lifetime arguments `regions` needs besides its own clauses: the
    /// bounds of `Self` by lifetimes that the trait and its supertraits
    /// have, and what their constraints say of associated types. The
    /// implementation was checked under what its header implies, `T: 'static`
    /// of `impl<T> Tr for &'static T`, which a goal does not (rustc's
    /// `impl_super_outlives`).
    pub(super) fn super_outlives_needs(
        &mut self,
        env: &[TraitRef],
        def: u32,
        (goal, regions): (&[TyId], &[Region]),
    ) {
        if self.semantics || !self.k.hosted {
            return;
        }
        let (mut pairs, at) = (Vec::new(), (0, self.out.marks_values));
        if self.bounds_self(def) {
            let space = regions.iter().map(|&r| Some(r)).collect();
            for r in self.supertrait_self_outlives(vec![(def, space)]) {
                components_at(&self.out.types, goal[0], at, RNode::Region(r), &mut pairs);
            }
        }
        if self.implies_constraints(def) {
            let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
            let tref = TraitRef {
                def,
                args: self.out.types.intern_list(&raws),
                targs: self.out.types.intern_list(goal),
            };
            let mut implied = Vec::new();
            self.implied_constraints(tref, &mut implied);
            for p in implied {
                if let super::Subject::Type(t) = p.subject {
                    components_at(&self.out.types, t, at, RNode::Region(p.bound), &mut pairs);
                }
            }
        }
        if !pairs.is_empty() {
            self.impl_outlives_needs(env, pairs);
        }
    }

    /// Whether trait `def` or a supertrait bounds `Self` by a lifetime.
    fn bounds_self(&mut self, def: u32) -> bool {
        if let Some(&known) = self.proofs.bounds_self.get(&def) {
            return known;
        }
        let closure = self.trait_closure(def);
        let traits = &self.out.traits;
        // Whether the headers of all of them are recorded.
        let settled = closure
            .iter()
            .all(|t| traits.supers.contains_key(t) || !traits.of_def.contains_key(t));
        let bounds = closure.iter().any(|&t| {
            self.out.traits.of_def.contains_key(&t) && !self.self_outlives_of(t).is_empty()
        });
        if bounds || settled {
            self.proofs.bounds_self.insert(def, bounds);
        }
        bounds
    }
}

impl Body<'_, '_> {
    /// Whether object `s`'s values for the associated types of trait
    /// `def` and its supertraits meet their declarations' built-in
    /// bounds, as `s` meets `def` at `node`; their trait bounds become
    /// goals at `node`, whose equalities' failure is the object's own
    /// (`members/direct-equality-reject`).
    pub(super) fn object_member_bounds(&mut self, node: NodeId, s: TyId, def: u32) -> Outcome {
        let closure = self.cx.trait_closure(def);
        self.object_equalities(node, s, &closure);
        for (decl, app, value) in self.cx.object_values(s, &closure) {
            let bits = (self.cx.out.records.assoc_bits.get(&decl).copied()).unwrap_or(SIZED_BOUND);
            if bits & SIZED_BOUND != 0 && (self.cx.tail_unsized(value) || self.relaxed_param(value))
            {
                return Outcome::Failed;
            }
            let traits = bits & IMPL_BUILTINS;
            if traits != 0
                && !(self.cx.out.records).implements_aliased(
                    &self.cx.out.types,
                    value,
                    traits,
                    &self.aliases,
                )
            {
                return Outcome::Failed;
            }
            let preds: Vec<TraitRef> = (self.cx.out.traits.preds_of(decl).iter())
                .map(|p| p.tref)
                .collect();
            if preds.is_empty() {
                continue;
            }
            let targs: Vec<T> = (self.cx.out.types.list(app.targs).iter())
                .map(|&t| T::canon(t))
                .collect();
            let regions = self.cx.instantiate_regions(app.args, None);
            let from = self.inf.projections.len();
            self.push_goals_at(node, &preds, &targs, &regions);
            for p in &mut self.inf.projections[from..] {
                p.quantified |= p.equality;
            }
        }
        Outcome::Proved
    }

    /// Requires at `node` the equalities that the traits `closure`, which
    /// object `s` meets, declare for their supertraits' associated types.
    fn object_equalities(&mut self, node: NodeId, s: TyId, closure: &[u32]) {
        let traits = &self.cx.out.traits;
        let of =
            |t: u32| (traits.supers_of(t).map(|p| p.tref)).filter(|p| traits.is_equality(p.def));
        if !closure.iter().any(|&t| of(t).next().is_some()) {
            return;
        }
        let refs = self.cx.out.object_refs(s);
        for r in refs.iter().filter(|r| closure.contains(&r.def)) {
            let traits = &self.cx.out.traits;
            let preds: Vec<TraitRef> = (traits.supers_of(r.def).map(|p| p.tref))
                .filter(|p| traits.is_equality(p.def))
                .collect();
            let targs: Vec<T> = (self.cx.out.types.list(r.targs).iter())
                .map(|&t| T::canon(t))
                .collect();
            let regions = self.cx.instantiate_regions(r.args, None);
            self.push_goals_at(node, &preds, &targs, &regions);
        }
    }
}
