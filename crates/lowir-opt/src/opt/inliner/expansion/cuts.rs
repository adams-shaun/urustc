//! Which callees have no partial copy. Many calls ask for one of the same
//! callee, and most have none, which takes a control flow graph to find out.

use std::cell::Cell;

use super::{InlineWave, InlineWaveRunner};

/// The largest cap that a callee had no cut within. It has none within a
/// smaller one either.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Uncut {
    cap: u32,
    first_iteration: bool,
    /// Whether the wave had visited the callee, which changes its body.
    visited: bool,
}

/// By function of the call graph. Empty until the first is noted.
#[derive(Default)]
pub(super) struct Uncuts(Vec<Cell<Uncut>>);

impl Uncuts {
    /// Forgets what is known of `f`, whose body may change.
    pub(super) fn forget(&mut self, f: usize) {
        if let Some(known) = self.0.get_mut(f) {
            known.set(Uncut::default());
        }
    }
}

impl InlineWaveRunner<'_> {
    fn uncut(&self, g: u32, (cap, first_iteration): (u32, bool)) -> Uncut {
        let visited = self.ahead_.as_ref().is_some_and(|ahead| ahead.is_past(g));
        Uncut {
            cap,
            first_iteration,
            visited,
        }
    }

    /// Whether callee `g`, another function than the caller, is known to have
    /// no cut within `cap`.
    pub(super) fn is_uncut(&self, g: u32, way: (u32, bool)) -> bool {
        let asked = self.uncut(g, way);
        let known = self.uncut_.0.get(g as usize).map(Cell::get);
        known.is_some_and(|known| {
            asked.cap <= known.cap
                && asked
                    == Uncut {
                        cap: asked.cap,
                        ..known
                    }
        })
    }

    pub(super) fn note_uncut(&self, g: u32, way: (u32, bool)) {
        if let Some(known) = self.uncut_.0.get(g as usize) {
            known.set(self.uncut(g, way));
        }
    }

    /// Makes room for the functions of a wave that makes partial copies.
    pub(super) fn expect_cuts(&mut self) {
        if self.wave_ == InlineWave::Late {
            self.uncut_ = Uncuts(vec![Cell::default(); self.graph_.functions.len()]);
        }
    }
}
