//! Array repeat expressions (`[value; count]`), and the copies that the
//! empty ones leave.

use super::{NEVER, UNIT, Val, Walk, constant};
use crate::names::NONE;
use crate::regions::relate::Variance;
use crate::regions::rty::RTy;
use crate::regions::{graph, rty};
use crate::syntax::{Kind, NodeId};
use crate::types::Fact;
use crate::types::ty::TyKind;

impl Walk<'_, '_> {
    /// `[operand; n]`. With an array target the operand coerces to the
    /// target's element at the operand. A zero-length repeat is an empty
    /// array (rustc evaluates and drops the operand): its coercion keeps
    /// only the requirements that avoid the element's own regions (a
    /// higher-ranked failure stays at the operand), and two more copies
    /// of the element's regions follow it, related to nothing
    /// (`promotion/cases-071`: the borrow region is the operand's plus
    /// three). Without a target its operand coerces, by the value rules
    /// and related to nothing, to a fresh copy of its type: the empty
    /// aggregate's element, which an unannotated binding adopts
    /// (`loans/storage-ends-...-010`: that copy is live only at the
    /// repeat).
    pub(super) fn repeat(&mut self, node: NodeId, operand: NodeId, target: Option<RTy>) -> Val {
        let typed = self.rx.typed;
        let pa9 = crate::regions::node_type(typed, self.file, node);
        // Type checking's element type is the operand's own unless an
        // expectation gave it another.
        let mut pending = match pa9.map(|ty| typed.types.kind(ty)) {
            Some(TyKind::Array { elem, .. }) => {
                Some(elem) == crate::regions::node_type(typed, self.file, operand)
            }
            _ => true,
        };
        let ty = match pa9 {
            Some(ty) => self.import_type(ty, &mut pending),
            None => UNIT,
        };
        // A symbolic length is never known empty.
        let (own, len_lo, len_hi, symbolic) = match self.rx.rt.kind(ty) {
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => (elem, len_lo, len_hi, None),
            TyKind::ArrayN { elem, len } => (elem, 1, 0, Some(len)),
            _ => return self.operand(operand),
        };
        let empty = len_lo == 0 && len_hi == 0;
        let mut fresh = false;
        // Without a target, type checking's element type is one when
        // determined and expected.
        let elem = match target.map(|t| self.rx.rt.kind(t)) {
            Some(TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }) => Some(elem),
            Some(_) => None,
            None => (!pending).then_some(own),
        };
        let (v, elem) = match elem {
            Some(elem) if empty => {
                let v = self.operand(operand);
                let mark = self.rx.g.edges.len();
                self.note_coerced(operand, elem);
                self.coerce(operand, v, elem, false);
                let mut own = Vec::new();
                self.rx
                    .rt
                    .visit(elem, 0, &mut |region, _| own.extend(rty::rg(region)));
                let edges = &mut self.rx.g.edges;
                let kept: Vec<graph::Edge> = edges
                    .drain(mark..)
                    .filter(|e| !own.contains(&e.long) && !own.contains(&e.short))
                    .collect();
                edges.extend(kept);
                for _ in 0..2 {
                    let g = &mut self.rx.g;
                    self.rx.rt.freshen(elem, &mut || g.var());
                }
                (v, elem)
            }
            Some(elem) if self.copies_at_lifetimes(node) => {
                // The copied value is a temporary, which may live longer.
                let g = &mut self.rx.g;
                let own = self.rx.rt.freshen(elem, &mut || g.var());
                let v = self.eval(operand, Some(own));
                self.copy_needs(node, own);
                (self.rx).relate(own, elem, Variance::Co, operand.index());
                (v, elem)
            }
            Some(elem) => (self.eval(operand, Some(elem)), elem),
            None => {
                let v = self.operand(operand);
                if self.copies_at_lifetimes(node) && v.ty != NEVER {
                    self.copy_needs(node, v.ty);
                }
                if !empty || v.ty == NEVER {
                    (v, v.ty)
                } else {
                    let g = &mut self.rx.g;
                    let elem = self.rx.rt.freshen(v.ty, &mut || g.var());
                    if elem != v.ty {
                        self.note_coerced(operand, elem);
                        if let Some(n) = self.note(operand) {
                            n.set_relate();
                        }
                        fresh = true;
                        self.unused_copies(operand, elem);
                    }
                    (v, elem)
                }
            }
        };
        if v.ty == NEVER {
            self.reachable = false;
        }
        let ty = match symbolic {
            Some(len) => self.rx.rt.t.intern(TyKind::ArrayN { elem, len }),
            None => self.rx.rt.t.intern(TyKind::Array {
                elem,
                len_lo,
                len_hi,
            }),
        };
        if fresh {
            self.fresh_empty = ty;
            self.fresh_node = node.index();
        }
        Val {
            ty,
            place: constant(empty || self.constant_use(v.place)),
        }
    }

    /// The element copies an untargeted zero-length repeat leaves unused
    /// after its operand's: two more, the first outliving the second (a
    /// same-shape coercion between them). Neither is a value's type, so
    /// neither is live ([`Self::adopts_empty`] adds a third).
    pub(super) fn unused_copies(&mut self, operand: NodeId, elem: RTy) {
        let g = &mut self.rx.g;
        let long = self.rx.rt.freshen(elem, &mut || g.var());
        let g = &mut self.rx.g;
        let short = self.rx.rt.freshen(elem, &mut || g.var());
        self.rx.relate(long, short, Variance::Co, operand.index());
    }

    /// Whether an unannotated binding's initializer `init` is the last
    /// zero-length repeat without a target, through groups: its value's
    /// type is already a fresh copy related to nothing, so the binding
    /// takes it as is (no second copy, no coercion). A repeat type
    /// checking typed with an open element (`Fact::OpenElement`: `[&x;
    /// 0]` for `let x = 0`) leaves one more unused copy as the binding
    /// takes its type, the reference's interning once the type is known
    /// (`loans/storage-ends-...-010`: `let a=[&x;0];` numbers `a`'s
    /// region `g3`, three unused copies, then `let b=a;`'s `g7`; an
    /// expression statement or a borrowed repeat adds none).
    pub(super) fn adopts_empty(&mut self, init: NodeId, v: Val) -> bool {
        let mut node = init;
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        let fresh = std::mem::replace(&mut self.fresh_empty, NONE);
        let adopted = fresh != NONE && fresh == v.ty && node.index() == self.fresh_node;
        if adopted
            && self
                .facts(node)
                .iter()
                .any(|&(_, f)| f == Fact::OpenElement)
        {
            let g = &mut self.rx.g;
            self.rx.rt.freshen(v.ty, &mut || g.var());
        }
        adopted
    }
}
