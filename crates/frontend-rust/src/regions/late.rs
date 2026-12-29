//! What a closure's late-bound lifetimes must be outlived by outside it.
//!
//! The body of `|x: &'a &str| kept = *x` knows that the `str`'s lifetime
//! outlives `'a`, a lifetime around the closure, and gives a value of the
//! first to a variable around it. The variable's lifetime can't name the
//! closure's own one, so `'a` must outlive it instead (rustc's
//! `try_propagate_universal_region_error`, which goes from a lifetime to
//! its `non_local_lower_bounds`).

use super::graph::{BodyMark, Graph, HIDDEN, INDEX, LOCAL, Rg, Scope, TAG, is_variable};
use crate::names::FxMap;

/// The late-bound lifetimes of closures that outlive one around them.
#[derive(Default)]
pub(super) struct Floors {
    /// Whether an input of a closure gives one such.
    any: bool,
    /// The regions around a closure that a late-bound lifetime reaches and
    /// that those it outlives answer for.
    answered: FxMap<(Rg, Rg), ()>,
}

impl Floors {
    pub(super) fn clear(&mut self) {
        self.any = false;
        self.answered.clear();
    }

    /// Whether others answer for what the late-bound lifetime of graph
    /// number `first + at` requires of `short`.
    pub(super) fn answered(&self, at: u32, short: Rg) -> bool {
        !self.answered.is_empty() && self.answered.contains_key(&(HIDDEN << TAG | at, short))
    }
}

impl Graph {
    /// A closure's late-bound lifetime outlives one around the closure by
    /// what its inputs imply.
    pub fn floor(&mut self) {
        self.floors.any = true;
    }

    /// Requires of the regions around closures that their late-bound
    /// lifetimes outlive what these reach around them.
    pub fn lower_late(&mut self) {
        if !self.floors.any {
            return;
        }
        let dead = std::mem::replace(&mut self.dead, false);
        let mut leaving: FxMap<Rg, Vec<u32>> = FxMap::default();
        for (at, edge) in self.edges.iter().enumerate() {
            leaving.entry(edge.long).or_default().push(at as u32);
        }
        for body in self.bodies.clone() {
            for at in body.hidden.0..body.hidden.1 {
                let late = HIDDEN << TAG | at;
                let scope = HIDDEN << TAG | body.hidden.0;
                let of = |s: Scope| matches!(s, Scope::Placeholder { of, .. } if of == scope);
                if !self.hidden[at as usize].scope.is_some_and(of) {
                    continue;
                }
                let floors = self.floors_of(late, &body);
                if !floors.is_empty() {
                    self.lower(late, &floors, &body, &mut leaving);
                }
            }
        }
        self.dead = dead;
    }

    /// The regions around closure `body` that its late-bound `late`
    /// outlives, but those another of them does.
    fn floors_of(&self, late: Rg, body: &BodyMark) -> Vec<Rg> {
        let mut floors = Vec::new();
        let mut own = vec![late];
        let mut at = 0;
        while let Some(&long) = own.get(at) {
            at += 1;
            for &(_, short) in self.assumptions.iter().filter(|given| given.0 == long) {
                let list = match body.surrounds(short) {
                    true => &mut floors,
                    false => &mut own,
                };
                if !list.contains(&short) {
                    list.push(short);
                }
            }
        }
        let mut at = 0;
        while let Some(&floor) = floors.get(at) {
            let mut below = vec![floor];
            let mut next = 0;
            while let Some(&long) = below.get(next) {
                next += 1;
                for &(l, short) in self.orders.iter().chain(&self.assumptions) {
                    if l == long && !below.contains(&short) {
                        below.push(short);
                    }
                }
            }
            floors.retain(|rg| *rg == floor || !below.contains(rg));
            at = floors.iter().position(|&rg| rg == floor).unwrap_or(at) + 1;
        }
        floors
    }

    /// Requires of `floors`, which `late` of closure `body` outlives, what
    /// `late` reaches around the closure.
    fn lower(
        &mut self,
        late: Rg,
        floors: &[Rg],
        body: &BodyMark,
        leaving: &mut FxMap<Rg, Vec<u32>>,
    ) {
        let mut seen: FxMap<Rg, ()> = FxMap::default();
        let mut stack = vec![late];
        while let Some(long) = stack.pop() {
            for k in leaving.get(&long).cloned().unwrap_or_default() {
                let edge = self.edges[k as usize];
                if seen.insert(edge.short, ()).is_some() {
                    continue;
                }
                if !body.surrounds(edge.short) {
                    if is_variable(edge.short) {
                        stack.push(edge.short);
                    }
                    continue;
                }
                // Between given lifetimes the check knows it by itself.
                if !is_variable(edge.short) && !floors.iter().any(|&rg| is_variable(rg)) {
                    continue;
                }
                self.floors.answered.insert((late, edge.short), ());
                if floors.contains(&edge.short) {
                    continue;
                }
                for &floor in floors {
                    let from = self.edges.len() as u32;
                    self.require(floor, edge.short, edge.source);
                    if self.edges.len() as u32 > from {
                        leaving.entry(floor).or_default().push(from);
                    }
                }
            }
        }
    }
}

impl BodyMark {
    /// Whether `rg` is a region around the closure.
    pub(super) fn surrounds(&self, rg: Rg) -> bool {
        match rg >> TAG {
            HIDDEN => (rg & INDEX) < self.hidden.0,
            _ if is_variable(rg) => (rg & INDEX) < self.vars,
            _ => rg != LOCAL,
        }
    }
}
