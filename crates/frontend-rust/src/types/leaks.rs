//! Bound lifetimes in the headers of two impls. `for<'a> fn(&'a u8)` and
//! `fn(&'b u8)` unify up to their lifetimes, yet no `'b` is every lifetime
//! `'a`: such headers name different types. rustc replaces a binder's own
//! lifetimes by placeholders and compares the headers; they are apart if a
//! placeholder would leak out of its binder: if it had to be
//!
//! - a lifetime from outside, an impl's own or `'static`,
//! - part of what a type parameter of an impl stands for (`fn(T)` beside
//!   `for<'a> fn(&'a u8)`), or
//! - another placeholder (`for<'a> fn(&'a u8, &'a u8)` beside `for<'a, 'b>
//!   fn(&'a u8, &'b u8)`).
//!
//! Two impls that only this keeps apart get the warning
//! `coherence_leak_check`.

use super::Cx;
use super::quantified::visit_regions;
use super::ty::{List, Region, TyId, TyKind};
use crate::names::{FxMap, NONE};

/// A type in a header, and how many of the binders around it are its own
/// header's: what a type parameter stands for starts anew.
type Side = (TyId, u32);

/// The binders around a pair of types, innermost first.
struct Binder {
    outer: u32,
    /// Its lifetimes by number, each side's beside the other's.
    pairs: [FxMap<u32, u32>; 2],
}

struct Walk<'a, 'b> {
    cx: &'a Cx<'b>,
    subst: &'a FxMap<u32, TyId>,
    binders: Vec<Binder>,
    pending: Vec<(Side, Side, u32)>,
}

impl Cx<'_> {
    /// Whether bound lifetimes keep headers `a` and `b` apart, which
    /// `subst` unifies.
    pub(super) fn headers_leak(&self, a: &[TyId], b: &[TyId], subst: &FxMap<u32, TyId>) -> bool {
        let mut walk = Walk {
            cx: self,
            subst,
            binders: Vec::new(),
            pending: (a.iter().zip(b))
                .map(|(&a, &b)| ((a, 0), (b, 0), NONE))
                .collect(),
        };
        while let Some((a, b, binder)) = walk.pending.pop() {
            if walk.types_leak(a, b, binder) {
                return true;
            }
        }
        false
    }
}

impl Walk<'_, '_> {
    /// Whether a lifetime of `a` or `b`, in `binder`, leaks. Their parts
    /// are left pending.
    fn types_leak(&mut self, a: Side, b: Side, binder: u32) -> bool {
        let types = &self.cx.out.types;
        for (side, other) in [(a, b), (b, a)] {
            if let TyKind::Param { def, .. } = types.kind(side.0) {
                if self.names_binder(other) {
                    return true;
                }
                match self.subst.get(&def) {
                    Some(&known) if known != other.0 => {
                        self.pending.push(((known, 0), other, binder));
                    }
                    _ => {}
                }
                return false;
            }
        }
        if a.0 == b.0 && !types.has_regions(a.0) {
            return false;
        }
        match (types.kind(a.0), types.kind(b.0)) {
            (
                TyKind::Reference {
                    region: r,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    region: s,
                    referent: y,
                    ..
                },
            ) => {
                self.pending.push(((x, a.1), (y, b.1), binder));
                self.leaks((r, a.1), (s, b.1), binder)
            }
            (
                TyKind::Adt {
                    args: r, targs: x, ..
                },
                TyKind::Adt {
                    args: s, targs: y, ..
                },
            )
            // No header names one, but the arms of a `match` do.
            | (
                TyKind::FnItem {
                    args: r, targs: x, ..
                },
                TyKind::FnItem {
                    args: s, targs: y, ..
                },
            ) => {
                self.each((x, a.1), (y, b.1), binder);
                self.any_leaks((r, a.1), (s, b.1), binder)
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                self.each((x, a.1), (y, b.1), binder);
                false
            }
            (
                TyKind::Function {
                    params: x,
                    result: p,
                    ..
                },
                TyKind::Function {
                    params: y,
                    result: q,
                    ..
                },
            ) => {
                let inner = self.enter(binder);
                self.each((x, a.1 + 1), (y, b.1 + 1), inner);
                self.pending.push(((p, a.1 + 1), (q, b.1 + 1), inner));
                false
            }
            (
                TyKind::Dynamic {
                    shape,
                    args: r,
                    targs: x,
                    region: l,
                },
                TyKind::Dynamic {
                    args: s,
                    targs: y,
                    region: m,
                    ..
                },
            ) => {
                let own = types.object_level(types.list(shape));
                let inner = match own {
                    0 => binder,
                    _ => self.enter(binder),
                };
                self.each((x, a.1 + own), (y, b.1 + own), inner);
                self.leaks((l, a.1), (m, b.1), binder)
                    || self.any_leaks((r, a.1 + own), (s, b.1 + own), inner)
            }
            (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. })
            | (TyKind::ArrayN { elem: x, .. }, TyKind::ArrayN { elem: y, .. }) => {
                self.pending.push(((x, a.1), (y, b.1), binder));
                false
            }
            // What a projection is, its lifetimes do not tell.
            _ => false,
        }
    }

    fn enter(&mut self, outer: u32) -> u32 {
        self.binders.push(Binder {
            outer,
            pairs: Default::default(),
        });
        self.binders.len() as u32 - 1
    }

    fn each(&mut self, (a, m): (List, u32), (b, n): (List, u32), binder: u32) {
        let types = &self.cx.out.types;
        let pairs = types.list(a).iter().zip(types.list(b));
        (self.pending).extend(pairs.map(|(&a, &b)| ((a, m), (b, n), binder)));
    }

    /// Whether type `t` names a lifetime of a binder around it.
    fn names_binder(&self, (t, own): Side) -> bool {
        visit_regions(
            &self.cx.out.types,
            &[(t, 0)],
            true,
            false,
            &mut |r, depth| (r.as_bound()).is_some_and(|(up, _)| up >= depth && up - depth < own),
        )
    }

    fn any_leaks(&mut self, (a, m): (List, u32), (b, n): (List, u32), binder: u32) -> bool {
        let types = &self.cx.out.types;
        let pairs: Vec<_> = (types.list(a).iter().zip(types.list(b)))
            .map(|(&a, &b)| (Region::from_raw(a), Region::from_raw(b)))
            .collect();
        (pairs.into_iter()).any(|(a, b)| self.leaks((a, m), (b, n), binder))
    }

    /// Whether lifetimes `a` and `b`, in `binder`, cannot be one, each with
    /// the number of its own header's binders around it.
    fn leaks(&mut self, a: (Region, u32), b: (Region, u32), binder: u32) -> bool {
        let own = |(r, own): (Region, u32)| r.as_bound().filter(|&(up, _)| up < own);
        match (own(a), own(b)) {
            (None, None) => false,
            (Some((up, i)), Some((other, j))) if up == other => {
                let mut at = binder;
                for _ in 0..up {
                    at = self.binders[at as usize].outer;
                }
                let [left, right] = &mut self.binders[at as usize].pairs;
                *left.entry(i).or_insert(j) != j || *right.entry(j).or_insert(i) != i
            }
            _ => true,
        }
    }
}
