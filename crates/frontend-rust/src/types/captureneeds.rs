//! What a trait of a closure requires of the regions it captured.
//!
//! `Clone`, `Copy` and the auto traits hold for a closure when they hold for
//! its captures, and an implementation may ask something of their lifetimes
//! (`unsafe impl Send for Q<'static>`). A use proves such a bound before
//! capture analysis knows the captures, and type checking names a closure
//! without their lifetimes. So a proof at a use records that the captures
//! must meet the trait ([`RNode::Meets`]), and what this needs of them is
//! proved once, after capture analysis. The region walk, which knows the
//! environment's lifetimes, requires it where the use is
//! ([`crate::regions`]).

use super::closure::CaptureMode;
use super::declregions::RNode;
use super::opaqueneeds::Place;
use super::ty::{List, TyId, TyKind};
use super::useneeds::Labels;
use super::{Cx, Typed};
use crate::names::NONE;
use crate::syntax::NodeId;

/// What one trait needs of a closure's captures ([`Typed::capture_needs`]).
#[derive(Clone, Debug)]
pub struct CaptureNeeds {
    /// The position among the environment's regions
    /// ([`crate::regions::rty::visit_env`]) of slot `1 + i`.
    pub slots: Vec<u32>,
    pub needs: Vec<(RNode, RNode, u8)>,
}

impl Cx<'_> {
    /// Records, while a use's proof is recorded, that trait `def` must hold
    /// for what closure `id` of type `ty` captured. Another crate's closure
    /// has no value in a body of this one, and one that names the regions of
    /// its environment meets the trait through its fields.
    pub(super) fn need_captures(&mut self, def: u32, ty: TyId, id: u32) {
        let own = (self.out.closures.recs.get(id as usize)).is_some_and(|r| !r.is_imported());
        let named = matches!(self.out.types.kind(ty), TyKind::Closure { args, .. }
            if args != List::EMPTY && !self.out.types.closures[id as usize].is_call_future());
        if own && !named && self.proofs.use_site && self.proofs.needs.is_some() {
            self.need(RNode::Held(ty), RNode::Meets(def));
            self.closure_owed.asked.push((id, def));
        }
    }

    /// Whether a recorded proof of `ty`, though it is known to hold, still
    /// needs something of what a closure in it captured, its suspensions
    /// hold or an opaque type hides.
    pub(super) fn asks_captures(&self, ty: TyId) -> bool {
        if !(self.proofs.use_site && self.proofs.needs.is_some()) {
            return false;
        }
        let types = &self.out.types;
        let holds = |id: u32| {
            let shape = &types.closures[id as usize];
            let own = !self.out.closures.recs[id as usize].is_imported();
            own || shape.generated.is_some() || shape.fields != List::EMPTY
        };
        let mut held = types.has_opaques(ty);
        if !held && !self.out.closures.recs.is_empty() {
            crate::regions::rty::visit_closures(types, ty, &|_| false, &mut |id, _| {
                held |= holds(id);
            });
        }
        held
    }

    /// Records what `Copy` needs of the regions of each value that a closure
    /// copies into its environment ([`Typed::capture_copies`]).
    pub(super) fn copy_captures(&mut self) {
        let Some(copy) = self.out.traits.lang_trait(super::traits::Lang::Copy) else {
            return;
        };
        if !self.records_uses() || self.out.records.lifetime_copies.is_empty() {
            return;
        }
        for id in 0..self.out.closures.recs.len() as u32 {
            let rec = &self.out.closures.recs[id as usize];
            if rec.is_imported() {
                continue;
            }
            let (body, site) = (rec.def, (rec.file, NodeId::from_index(rec.node)));
            let owned: Vec<(u32, TyId)> = (0..)
                .zip(&rec.captures)
                .filter(|(_, c)| c.mode == CaptureMode::ByValue)
                .map(|(at, c)| (at, c.ty))
                .collect();
            self.out.records.enter_body(body);
            let env = self.assumptions(body);
            for (at, ty) in owned {
                if let Some(needs) = self.copy_needs_of(&env, copy, ty, site) {
                    self.out.capture_copies.insert((id, at), needs);
                }
            }
            self.out.records.enter_body(NONE);
        }
    }

    /// Proves the traits that uses asked of closures for their captures, and
    /// keeps what the proofs need ([`Typed::capture_needs`]). A capture that
    /// is a closure asks the trait of its own captures.
    pub(super) fn settle_capture_needs(&mut self) {
        let mut asked = std::mem::take(&mut self.closure_owed.asked);
        let mut seen = crate::names::FxSet::default();
        while let Some((id, def)) = asked.pop() {
            if !seen.insert((id, def)) {
                continue;
            }
            if let Some(needs) = self.capture_needs(id, def) {
                self.out.capture_needs.insert((id, def), needs);
                let body = self.out.closures.recs[id as usize].def;
                self.note_opaques(Place::Captured(id, def), body);
            }
            asked.append(&mut self.closure_owed.asked);
        }
    }

    fn capture_needs(&mut self, id: u32, def: u32) -> Option<CaptureNeeds> {
        let rec = &self.out.closures.recs[id as usize];
        let (body, site) = (rec.def, (rec.file, NodeId::from_index(rec.node)));
        let fields: List = self.out.types.closures[id as usize].fields;
        let fields: Vec<TyId> = self.out.types.list(fields).to_vec();
        self.out.records.enter_body(body);
        let env = self.assumptions(body);
        let mark = self.out.types.mark();
        let mut next = 1;
        let fields: Vec<TyId> = (fields.into_iter())
            .map(|t| self.label_with(t, 0, &mut next, Labels::ALL))
            .collect();
        let mut slots = vec![NONE; next as usize - 1];
        let (mut at, mut budget) = (0, 1 << 16);
        for &t in &fields {
            crate::regions::rty::visit_free(&self.out.types, t, 0, &mut budget, &mut |r| {
                if let Some(slot) = r.as_var().and_then(|n| slots.get_mut(n as usize - 1)) {
                    *slot = at;
                }
                at += 1;
            });
        }
        let concrete = std::mem::replace(&mut self.out.concrete_outputs, true);
        // One that does not meet the trait is an error, or moves.
        let mut holds = true;
        let needs = self.recorded_needs(site, |cx| {
            holds = (fields.iter()).all(|&t| cx.goal_needs(&env, (def, &[t], &[]), site));
        });
        self.out.concrete_outputs = concrete;
        self.forget_unnamed(mark, needs.iter().map(|n| n.0));
        self.out.records.enter_body(NONE);
        (holds && !needs.is_empty()).then_some(CaptureNeeds { slots, needs })
    }
}

impl Typed {
    /// What trait `def` needs of the captures of closure type `kind`.
    pub(crate) fn needs_of_captures(&self, kind: TyKind, def: u32) -> Option<&CaptureNeeds> {
        let TyKind::Closure { id, .. } = kind else {
            return None;
        };
        self.capture_needs.get(&(id, def))
    }
}
