//! Where-clauses that are apart in their lifetimes alone: `T: A<'a>` beside
//! `T: A<'b>`. Each clause is a goal of its declaration, and one that names
//! no lifetime of its own (`for<'x>`) has two answers here, whose choice no
//! rule decides. A quantified clause's goal is not judged so.

use super::declproof::{erase_deep, match_erased};
use super::traits::{Lang, TraitPred, TraitRef};
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::FxMap;
use crate::syntax::NodeId;

const AMBIGUOUS: &str = "ambiguous trait assumptions in declaration";

impl Cx<'_> {
    /// Requires that no two of `owner`'s clauses are apart in lifetimes
    /// alone, `own` being the ones it writes. Gives `owner`'s environment if
    /// that took one.
    pub(super) fn check_clause_lifetimes(
        &mut self,
        owner: u32,
        own: &[TraitPred],
    ) -> TResult<Option<std::sync::Arc<Vec<TraitRef>>>> {
        let clauses = self.compared_clauses(owner, own);
        if clauses.len() < 2 {
            return Ok(None);
        }
        // Free regions are erased; a function pointer's bound regions
        // keep the predicates apart (`trait-binder-different-assumptions`).
        let mut memo = FxMap::default();
        let mut seen: FxMap<(u32, TyId), (usize, TraitRef)> = FxMap::default();
        let mut projected_env: Option<std::sync::Arc<Vec<TraitRef>>> = None;
        for (at, p) in clauses.iter().enumerate() {
            // Equalities apart in their values (lifetimes included) are
            // ambiguous only where a use demands their projection
            // ([`super::assoc::conflicting_equality`]; rustc and the
            // reference accept `T: A<Out = &'a u8>, T: A<Out = &'b u8>`
            // alone). Their trait applications are compared here.
            if self.out.traits.is_equality(p.tref.def) {
                continue;
            }
            let mut items: Vec<TyId> = self.out.types.list(p.tref.targs).to_vec();
            // Assumptions compare in normal form (rustc normalizes the
            // environment: `B<'b, <T as A>::Out>` is `B<'b, u8>` beside
            // `B<'a, u8>`, `independent-assumptions/lifetime-projected`).
            if items.iter().any(|&t| self.out.types.has_projections(t)) {
                let env = match &projected_env {
                    Some(env) => std::sync::Arc::clone(env),
                    None => {
                        let env = std::sync::Arc::new(self.assumptions(owner));
                        projected_env = Some(std::sync::Arc::clone(&env));
                        env
                    }
                };
                for t in &mut items {
                    *t = self.normalize_assuming(*t, &env);
                }
            }
            let normal = TraitRef {
                targs: self.out.types.intern_list(&items),
                ..p.tref
            };
            let normal = self.alpha_normal(normal);
            let erased: Vec<TyId> = items
                .into_iter()
                .map(|t| erase_deep(&mut self.out.types, t, &mut memo))
                .collect();
            let key = (p.tref.def, self.out.types.tuple(&erased));
            // Equal normal forms are one assumption (`explicit`).
            let &mut (first, other) = seen.entry(key).or_insert((at, normal));
            if other == normal || self.bounded_marker(&normal) {
                continue;
            }
            let goal = [first, at]
                .into_iter()
                .find(|&k| !self.binds_lifetimes(&clauses[k].tref));
            if let Some(goal) = goal {
                let q = clauses[goal];
                return Err(self.error(q.file, NodeId::from_index(q.node), AMBIGUOUS));
            }
            if !self.proofs.apart.contains(&(other, normal)) {
                self.proofs.apart.push((other, normal));
            }
        }
        Ok(projected_env)
    }

    /// Whether the clause `a` of `env`, which meets a use's goal over the
    /// erased `goal`, is apart from another that does in lifetimes alone. (A
    /// goal for all lifetimes takes the clause that holds for them.)
    pub(super) fn clause_of_two(
        &mut self,
        env: &[TraitRef],
        a: TraitRef,
        (goal, regions): (&[TyId], &[Region]),
    ) -> bool {
        if regions.iter().any(|&r| super::quantified::is_local(r)) {
            return false;
        }
        let a = self.alpha_normal(a);
        let mut memo = FxMap::default();
        for &other in env.iter().filter(|r| r.def == a.def) {
            let normal = self.alpha_normal(other);
            let pair = |p: &(TraitRef, TraitRef)| *p == (a, normal) || *p == (normal, a);
            if !self.proofs.apart.iter().any(pair) {
                continue;
            }
            let items: Vec<TyId> = self.out.types.list(other.targs).to_vec();
            let met = items.iter().zip(goal).all(|(&t, &g)| {
                let t = erase_deep(&mut self.out.types, t, &mut memo);
                match_erased(&mut self.out.types, t, g, &[], &mut [])
            });
            if met {
                return true;
            }
        }
        false
    }

    /// Whether `r` names lifetimes of a `for<..>` of its own.
    fn binds_lifetimes(&self, r: &TraitRef) -> bool {
        self.out.traits.quantified_refs.contains_key(r)
            || super::quantified::ref_has_local(&self.out.types, r)
    }

    /// The clauses to compare in `owner`, which writes `own`: those that name
    /// lifetimes, after those of the trait or impl it is a member of if one
    /// of its own does, and each with the supertraits that name one.
    fn compared_clauses(&mut self, owner: u32, own: &[TraitPred]) -> Vec<TraitPred> {
        let traits = &self.out.traits;
        let mut clauses = match self.holder_of(owner) {
            Some(holder) if own.iter().any(|p| self.implies_lifetimes(&p.tref)) => {
                let of_trait = traits.of_def.contains_key(&holder);
                let bounds_member = |p: &&TraitPred| of_trait && self.bounds_member(p);
                let shared = traits.preds_of(holder).iter();
                shared.filter(|p| !bounds_member(p)).copied().collect()
            }
            _ => Vec::new(),
        };
        clauses.extend_from_slice(own);
        for at in 0..clauses.len() {
            let p = clauses[at];
            if !self.implies_lifetimes(&p.tref) {
                continue;
            }
            for tref in self.close_supers(vec![p.tref]).split_off(1) {
                if self.applies_lifetimes(&tref) {
                    clauses.push(TraitPred { tref, ..p });
                }
            }
        }
        // (A projection's value may name one.)
        clauses.retain(|p| {
            let types = &self.out.types;
            let mut targs = types.list(p.tref.targs).iter();
            self.applies_lifetimes(&p.tref) || targs.any(|&t| types.has_projections(t))
        });
        clauses
    }

    /// The trait or impl that function `def` is a member of.
    pub(super) fn holder_of(&self, def: u32) -> Option<u32> {
        let traits = &self.out.traits;
        match traits.member_of.get(&def) {
            Some(&at) => Some(traits.decls[at as usize].def),
            None => self.impl_of_member(def),
        }
    }

    /// Whether the clause `r` or what it implies names a lifetime.
    fn implies_lifetimes(&self, r: &TraitRef) -> bool {
        self.applies_lifetimes(r) || self.supers_name_lifetimes(r.def)
    }

    fn applies_lifetimes(&self, r: &TraitRef) -> bool {
        let types = &self.out.types;
        let mut targs = types.list(r.targs).iter();
        r.args != List::EMPTY || targs.any(|&t| types.mentions_region(t))
    }

    /// Whether a supertrait of trait `def`, however far, is applied to
    /// lifetimes.
    fn supers_name_lifetimes(&self, def: u32) -> bool {
        if let Some(&named) = self.proofs.lifetime_supers.borrow().get(&def) {
            return named;
        }
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut stack = vec![def];
        let mut named = false;
        while let Some(t) = stack.pop() {
            if seen.insert(t, ()).is_none() {
                for p in self.out.traits.supers_of(t) {
                    named |= self.applies_lifetimes(&p.tref);
                    stack.push(p.tref.def);
                }
            }
        }
        (self.proofs.lifetime_supers.borrow_mut()).insert(def, named);
        named
    }

    /// Whether the clause `p` of a trait is about one of its associated
    /// types, whose bound it is then (`where Self::Item: A<'a>`).
    fn bounds_member(&self, p: &TraitPred) -> bool {
        let types = &self.out.types;
        let subject = types.list(p.tref.targs).first();
        subject.is_some_and(|&t| matches!(types.kind(t), TyKind::Projection { .. }))
    }

    /// Whether something decides `r` before any clause does: `Sized`, and
    /// an auto trait that its subject's own bounds state.
    fn bounded_marker(&mut self, r: &TraitRef) -> bool {
        if self.out.traits.lang_of(r.def) == Some(Lang::Sized) {
            return true;
        }
        let subject = self.out.types.list(r.targs).first().copied();
        self.out.traits.is_auto(r.def)
            && subject.is_some_and(|t| !self.out.alias_bounds(t, r.def).0.is_empty())
    }
}
