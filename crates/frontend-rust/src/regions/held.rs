//! What a closure's or an opaque type holds, in a use's requirements.
//!
//! An impl's `F: 'static` at `G(|| v.len())` is about what the closure
//! captured. Type checking names a closure without its environment's
//! regions and records such a requirement of the type itself
//! ([`crate::types::RNode::Held`]); here the type takes the regions the
//! walk gave the closure's value, or will ([`super::walk::Walk`]).

use super::Rx;
use super::graph::{Rg, STATIC};
use super::rty::{self, RTy};
use crate::types::RNode;
use crate::types::ty::{Region, TyId, TyKind};

impl Rx<'_> {
    /// Type `ty` of a recorded requirement, its closures with the
    /// environments of their values ([`rty::RTypes::closure_args`]) and
    /// each region it names itself `region`'s, or a fresh one.
    pub(super) fn held_type(
        &mut self,
        ty: TyId,
        region: &mut dyn FnMut(Region, &mut Rx<'_>) -> Option<Rg>,
    ) -> RTy {
        let typed = self.typed;
        let filled = std::mem::replace(&mut self.rt.fill, true);
        let mut named: Vec<Region> = Vec::new();
        self.rt.import(&typed.types, ty, &mut |r, _| {
            if r != Region::AUTOREF && !named.contains(&r) {
                named.push(r);
            }
            r
        });
        self.rt.fill = false;
        let named: Vec<(Region, Rg)> = named
            .into_iter()
            .filter_map(|r| Some((r, region(r, self)?)))
            .collect();
        self.rt.fill = true;
        let g = &mut self.g;
        let ty = self
            .rt
            .import(&typed.types, ty, &mut |r, depth| match r.as_bound() {
                Some((d, _)) if d < depth => r,
                _ => {
                    let known = named.iter().find(|n| n.0 == r);
                    rty::region(known.map_or_else(|| g.var(), |n| n.1))
                }
            });
        self.rt.fill = filled;
        ty
    }

    /// The regions of closure type `ty`'s environment, in order.
    pub(super) fn environment(&self, ty: RTy) -> Vec<Rg> {
        let TyKind::Closure { args, .. } = self.rt.kind(ty) else {
            return Vec::new();
        };
        let args = self.rt.list(args).iter();
        args.map(|&raw| rty::rg(Region::from_raw(raw)).unwrap_or(STATIC))
            .collect()
    }

    /// Pushes the pairs `long: short` that trait `def` needs of the captures
    /// of closure type `ty` in the hidden type of an opaque one; `region`
    /// gives the regions of the item's own lifetimes.
    pub(super) fn captured_pairs(
        &mut self,
        ty: RTy,
        def: u32,
        region: &dyn Fn(Region) -> Option<Rg>,
        pairs: &mut Vec<(Rg, Rg)>,
    ) {
        let Some(known) = self.typed.needs_of_captures(self.rt.kind(ty), def) else {
            return;
        };
        let environment = self.environment(ty);
        let slot = |r: Region| match r.as_var() {
            Some(n) => (known.slots.get((n as usize).checked_sub(1)?))
                .and_then(|&at| environment.get(at as usize).copied()),
            None => region(r),
        };
        for &(long, short, _) in &known.needs {
            match (long, short) {
                (RNode::Region(a), RNode::Region(b)) => {
                    pairs.extend(slot(a).zip(slot(b)));
                }
                (RNode::Param(t) | RNode::Held(t), RNode::Region(b)) => {
                    if let Some(b) = slot(b) {
                        let ty = self.held_type(t, &mut |r, _| slot(r));
                        self.outlives(ty, b, pairs);
                    }
                }
                (RNode::Held(t), RNode::Meets(def)) => {
                    let ty = self.held_type(t, &mut |r, _| slot(r));
                    self.captured_pairs(ty, def, region, pairs);
                }
                _ => {}
            }
        }
    }
}
