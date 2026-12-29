//! Destructuring assignments ([`crate::types::destructure`]): rustc's
//! `let` of fresh bindings, then one assignment per leaf. The right
//! operand flows into the assignee's type with fresh regions (the
//! bindings' types, which BodyIR's temporary has); then, left to right,
//! each leaf's component flows into the leaf's place, at the right
//! operand (the reference's position: `(*r, _) = (x, 0)` for `x: &'b
//! u32` into `*r: &'a u32` fails there). A deferred binding takes its
//! component's type, as its first plain assignment takes the value's.

use super::{Place, RTy, UNIT, Val, Walk};
use crate::names::NONE;
use crate::regions::relate::Variance;
use crate::syntax::{Kind, NodeId};
use crate::types::destructure::{AssigneeKind, assignees, names_unit};

impl Walk<'_, '_> {
    /// A destructuring assignment of `right` to assignee `left`.
    pub(super) fn destructure(&mut self, left: NodeId, right: NodeId) -> Val {
        let unit = |path| names_unit(self.facts(path));
        let entries = assignees(self.ast, self.configured, left, unit);
        let target = match crate::regions::node_type(self.rx.typed, self.file, left) {
            Some(t) => self.fresh_type(t),
            None => UNIT,
        };
        let saved = std::mem::replace(&mut self.static_scope, false);
        self.extending = true;
        self.expr(right, Some(target));
        self.static_scope = saved;
        let mut types: Vec<RTy> = Vec::with_capacity(entries.len());
        for e in &entries {
            let ty = match e.parent {
                NONE => target,
                parent => {
                    let input = types[parent as usize];
                    let parent = &entries[parent as usize];
                    let typed = self.rx.typed;
                    let part =
                        crate::regions::node_type(typed, self.file, parent.outer).and_then(|t| {
                            let known = (&typed.types, &*typed.adts);
                            e.part(parent, t, known, |node| self.facts(node))
                        });
                    match part {
                        Some(part) => {
                            let args = self.adt_region_args(input);
                            self.part(parent.node, input, part, &args)
                        }
                        None => UNIT,
                    }
                }
            };
            // The lifetimes that a constructor's path writes, as a pattern's.
            let path = match e.kind {
                AssigneeKind::Constructor { path, .. } | AssigneeKind::Record { path, .. } => {
                    Some(path)
                }
                AssigneeKind::Unit => Some(e.node),
                _ => None,
            };
            let written = path.and_then(|path| self.ascribed(e.node, path, ty));
            types.push(written.unwrap_or(ty));
            if e.kind != AssigneeKind::Place {
                continue;
            }
            if let Some(def) = self.take_deferred(e.outer) {
                self.locals.insert(def, ty);
                self.eval(e.outer, None);
                continue;
            }
            let place = self.eval(e.outer, None);
            if ty != UNIT {
                self.rx.relate(ty, place.ty, Variance::Co, right.index());
            }
        }
        Val {
            ty: UNIT,
            place: Place::Local,
        }
    }

    /// The type of `value`, which replaces that of `place` of type `ty`: its
    /// own if that one is destroyed first, which `value` waits for (rustc's
    /// temporary in `build_drop_and_replace`), so the place holds nothing
    /// of the old value's lifetimes then. A place expression or a method's
    /// result has its own type anyway.
    pub(super) fn replacing_type(&mut self, (place, value): (NodeId, NodeId), ty: RTy) -> RTy {
        let typed = self.rx.typed;
        let erased = typed.node_types[self.file as usize][place.index() as usize];
        let destroyed = erased == crate::names::NONE || typed.layouts.may_drop(erased);
        if !destroyed || !self.rx.rt.t.has_regions(ty) {
            return ty;
        }
        if let Kind::Path { .. } | Kind::Field { .. } | Kind::MethodCall { .. } =
            self.ast.node(self.tail_leaf(value)).kind
        {
            return ty;
        }
        let g = &mut self.rx.g;
        self.rx.rt.freshen(ty, &mut || g.var())
    }
}
