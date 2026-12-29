//! Stack slot sharing for large Rust locals with disjoint storage lifetimes.
//!
//! Typed bodies carry Rust's `StmtKind::Live`, `StmtKind::Dead`, and
//! `StmtKind::EndStorage` storage markers, which LowIR itself does not retain.
//! Large object locals (`>= 128` bytes) whose addresses are borrowed, dropped,
//! or passed to calls cannot be proved non-escaping after lowering, so without
//! coloring them here each branch or sequential scope retains its own stack
//! space. Coloring their disjoint storage lifetimes reuses one `obj_slot` per
//! non-interfering color while keeping small and copy-only locals untouched so
//! downstream LowIR copy coalescing and scalar promotion run unchanged.

use super::aggr::Repr;
use super::direct::FIRST_PARAM_SLOT;
use super::func::Frame;
use super::{LResult, Lower};
use crate::bodies::{Place, Role, Rvalue, StmtKind, Term as BodyTerm};
use crate::names::NONE;

const MIN_SHARED_BYTES: u64 = 128;
const MAX_SHARED_ALIGN: u32 = 16;
const MAX_TRACKED_LOCALS: usize = 512;
const MAX_FLOW_SWEEPS: usize = 64;
const MAX_CHAIN_STEPS: usize = 256;

#[inline]
fn set_bit(bits: &mut [u64], idx: usize) {
    bits[idx / 64] |= 1u64 << (idx % 64);
}

#[inline]
fn clear_bit(bits: &mut [u64], idx: usize) {
    bits[idx / 64] &= !(1u64 << (idx % 64));
}

#[inline]
fn has_bit(bits: &[u64], idx: usize) -> bool {
    (bits[idx / 64] & (1u64 << (idx % 64))) != 0
}

#[derive(Clone, Copy)]
struct Group {
    root: u32,
    size: u64,
    align: u32,
}

impl Lower<'_> {
    /// Plans shared `obj_slot` assignments for large (`>= 128` B) borrowed,
    /// dropped, or call-touched locals with disjoint storage lifetimes.
    ///
    /// Returns an empty vector when nothing can be shared, or a per-local
    /// slice where shared locals map to their allocated `obj_slot` and all
    /// others hold [`NONE`].
    pub(super) fn plan_large_local_slots(
        &mut self,
        frame: Frame,
        locals: std::ops::Range<usize>,
    ) -> LResult<Vec<u32>> {
        let n_locals = locals.len();
        if !self.f.direct.on() || self.in_activation() || n_locals < 2 {
            return Ok(Vec::new());
        }
        let [_, values, _, blocks, _] = self.b.ranges(self.f.body);
        if blocks.is_empty() {
            return Ok(Vec::new());
        }

        // 1. Resolve `made_for` chains to their target local so a match merge
        //    local and its binding live in one storage group.
        let mut root_of = vec![NONE; n_locals];
        for (l, slot) in root_of.iter_mut().enumerate() {
            let mut at = l;
            let mut steps = 0;
            *slot = loop {
                match self.made_for(frame, at) {
                    Some(home) if home >= FIRST_PARAM_SLOT => break NONE,
                    Some(home) if steps < MAX_CHAIN_STEPS => at = home as usize,
                    _ => break at as u32,
                }
                steps += 1;
            };
        }

        // 2. Mark locals touched by a call (as argument or direct call home),
        //    alongside borrowed/dropped locals (`self.f.borrowed`), so pure
        //    non-call copy temporaries remain separate for `originals.rs`.
        let mut eligible_root = vec![false; n_locals];
        for (&root, &borrowed) in root_of.iter().zip(&self.f.borrowed[..n_locals]) {
            if root != NONE && borrowed {
                eligible_root[root as usize] = true;
            }
        }
        for (vi, val) in self.b.values[values.clone()].iter().enumerate() {
            if let Rvalue::Call { args, .. } = val.rvalue {
                let home = self.f.direct.home[vi];
                if (home as usize) < n_locals {
                    let root = root_of[home as usize];
                    if root != NONE {
                        eligible_root[root as usize] = true;
                    }
                }
                for &arg in self.args_of(args) {
                    let mut cur = arg;
                    while let Rvalue::Constrain(inner) =
                        self.b.values[frame.values + cur as usize].rvalue
                    {
                        cur = inner;
                    }
                    let place = match self.b.values[frame.values + cur as usize].rvalue {
                        Rvalue::Read(p) | Rvalue::Borrow(p) => Some(p),
                        _ => None,
                    };
                    if let Some(p) = place
                        && let Some(l) = self.root_local(frame, p)
                        && (l as usize) < n_locals
                    {
                        let root = root_of[l as usize];
                        if root != NONE {
                            eligible_root[root as usize] = true;
                        }
                    }
                }
            }
        }

        // 3. Collect large (`>= 128` B, `align <= 16`) root local groups.
        let mut groups: Vec<Group> = Vec::new();
        for (index, at) in locals.clone().enumerate() {
            if root_of[index] != index as u32 || !eligible_root[index] {
                continue;
            }
            let local = self.b.locals[at];
            if !matches!(local.role, Role::Binding | Role::Merge)
                || self.framed_local(index as u32).is_some()
                || !self.f.used_locals[index]
                || self.passes(index)
                || self.is_returned(index)
            {
                continue;
            }
            if let Repr::Obj { size, align, .. } = self.repr_at(frame, local.ty, local.source)?
                && size >= MIN_SHARED_BYTES
                && align <= MAX_SHARED_ALIGN
            {
                groups.push(Group {
                    root: index as u32,
                    size,
                    align,
                });
            }
        }
        if groups.len() < 2 {
            return Ok(Vec::new());
        }
        groups.sort_unstable_by(|a, b| {
            b.size
                .cmp(&a.size)
                .then_with(|| b.align.cmp(&a.align))
                .then_with(|| a.root.cmp(&b.root))
        });

        // 4. Assign one bit per tracked local (each root + all its `made_for`
        //    children) so `Dead(child)` never prematurely kills its root.
        let mut root_to_group = vec![NONE; n_locals];
        let mut bit_of = vec![NONE; n_locals];
        let mut group_of_bit: Vec<u32> = Vec::new();
        let mut kept_groups = 0usize;
        let mut children_per_root: Vec<Vec<u32>> = vec![Vec::new(); n_locals];
        for (l, &root) in root_of.iter().enumerate() {
            if root != NONE && root != l as u32 {
                children_per_root[root as usize].push(l as u32);
            }
        }
        for (gi, g) in groups.iter().enumerate() {
            let need = 1 + children_per_root[g.root as usize].len();
            if group_of_bit.len() + need > MAX_TRACKED_LOCALS {
                break;
            }
            root_to_group[g.root as usize] = gi as u32;
            bit_of[g.root as usize] = group_of_bit.len() as u32;
            group_of_bit.push(gi as u32);
            for &child in &children_per_root[g.root as usize] {
                bit_of[child as usize] = group_of_bit.len() as u32;
                group_of_bit.push(gi as u32);
            }
            kept_groups += 1;
        }
        groups.truncate(kept_groups);
        if groups.len() < 2 {
            return Ok(Vec::new());
        }
        let n_bits = group_of_bit.len();
        let words = n_bits.div_ceil(64);

        // 5. Map each late value to the tracked local bits it defers reading.
        let n_vals = values.len();
        let mut late_bits: Vec<Vec<u16>> = vec![Vec::new(); n_vals];
        for (v, slot) in late_bits.iter_mut().enumerate() {
            if !self.late(v as u32) || self.f.unused[v] {
                continue;
            }
            let mut found = Vec::new();
            let mut work = vec![v as u32];
            while let Some(cur) = work.pop() {
                if let Some(place) = self.copied(frame, cur, &self.f.direct) {
                    if let Some(l) = self.root_local(frame, place)
                        && (l as usize) < n_locals
                        && bit_of[l as usize] != NONE
                    {
                        let b = bit_of[l as usize] as u16;
                        if !found.contains(&b) {
                            found.push(b);
                        }
                    }
                    continue;
                }
                match self.b.values[frame.values + cur as usize].rvalue {
                    Rvalue::Constrain(inner) => work.push(inner),
                    Rvalue::Aggregate { args, .. } => {
                        for &arg in self.args_of(args) {
                            if self.late(arg) {
                                work.push(arg);
                            }
                        }
                    }
                    _ => {}
                }
            }
            *slot = found;
        }

        // 6. Collect all reachable body blocks across normal, unwind, and
        //    cleanup edges.
        let n_blocks = blocks.len();
        let body_blocks = &self.b.blocks[blocks.clone()];
        let mut reachable = vec![false; n_blocks];
        let mut order = Vec::with_capacity(n_blocks);
        let mut stack = vec![0u32];
        reachable[0] = true;
        while let Some(b) = stack.pop() {
            order.push(b);
            let push_edge = |t: u32, reachable: &mut [bool], stack: &mut Vec<u32>| {
                if t != NONE && (t as usize) < n_blocks && !reachable[t as usize] {
                    reachable[t as usize] = true;
                    stack.push(t);
                }
            };
            match body_blocks[b as usize].term {
                BodyTerm::Jump(t) | BodyTerm::FalseEdge { real: t, .. } => {
                    push_edge(t, &mut reachable, &mut stack);
                }
                BodyTerm::Branch { then, els, .. } => {
                    push_edge(els, &mut reachable, &mut stack);
                    push_edge(then, &mut reachable, &mut stack);
                }
                BodyTerm::Unwind {
                    next,
                    cleanup,
                    resume,
                }
                | BodyTerm::Cleanup {
                    next,
                    cleanup,
                    resume,
                } => {
                    push_edge(resume, &mut reachable, &mut stack);
                    push_edge(cleanup, &mut reachable, &mut stack);
                    push_edge(next, &mut reachable, &mut stack);
                }
                BodyTerm::Suspend { next, cancel, .. } => {
                    push_edge(cancel, &mut reachable, &mut stack);
                    push_edge(next, &mut reachable, &mut stack);
                }
                BodyTerm::Return(_)
                | BodyTerm::Unreachable
                | BodyTerm::Open
                | BodyTerm::Resume
                | BodyTerm::Cancelled => {}
            }
        }

        // 7. Forward may-be-live dataflow over storage markers and direct
        //    value homes (`home[v]` can write a local before `Live(l)`).
        let mut live_in = vec![0u64; n_blocks * words];
        let mut live_out = vec![0u64; n_blocks * words];
        let mut cur = vec![0u64; words];
        let mut converged = false;
        for _ in 0..MAX_FLOW_SWEEPS {
            let mut changed = false;
            for &b in &order {
                let bi = b as usize;
                cur.copy_from_slice(&live_in[bi * words..(bi + 1) * words]);
                let rec = body_blocks[bi];
                for at in rec.first..rec.end {
                    self.step_storage_liveness(
                        frame,
                        self.b.stmts[at as usize].kind,
                        &bit_of,
                        &mut cur,
                    );
                }
                let out_slice = &mut live_out[bi * words..(bi + 1) * words];
                if out_slice != cur.as_slice() {
                    out_slice.copy_from_slice(&cur);
                    changed = true;
                }
                let mut prop = |t: u32| {
                    if t == NONE || (t as usize) >= n_blocks {
                        return;
                    }
                    let ti = t as usize;
                    for w in 0..words {
                        let before = live_in[ti * words + w];
                        let after = before | cur[w];
                        if after != before {
                            live_in[ti * words + w] = after;
                            changed = true;
                        }
                    }
                };
                match rec.term {
                    BodyTerm::Jump(t) | BodyTerm::FalseEdge { real: t, .. } => prop(t),
                    BodyTerm::Branch { then, els, .. } => {
                        prop(then);
                        prop(els);
                    }
                    BodyTerm::Unwind {
                        next,
                        cleanup,
                        resume,
                    }
                    | BodyTerm::Cleanup {
                        next,
                        cleanup,
                        resume,
                    } => {
                        prop(next);
                        prop(cleanup);
                        prop(resume);
                    }
                    BodyTerm::Suspend { next, cancel, .. } => {
                        prop(next);
                        prop(cancel);
                    }
                    BodyTerm::Return(_)
                    | BodyTerm::Unreachable
                    | BodyTerm::Open
                    | BodyTerm::Resume
                    | BodyTerm::Cancelled => {}
                }
            }
            if !changed {
                converged = true;
                break;
            }
        }
        if !converged {
            return Ok(Vec::new());
        }

        // 8. Build bit-level interference and verify no tracked local is
        //    touched while not live (including deferred late reads).
        let mut meets = vec![0u64; n_bits * words];
        let mut bad_group = vec![false; groups.len()];
        let record_bit = |b: usize, cur: &[u64], meets: &mut [u64]| {
            let row = b * words;
            for w in 0..words {
                meets[row + w] |= cur[w];
            }
        };
        for &blk in &order {
            let bi = blk as usize;
            cur.copy_from_slice(&live_in[bi * words..(bi + 1) * words]);
            for w in 0..words {
                let mut bits = cur[w];
                while bits != 0 {
                    let b = w * 64 + bits.trailing_zeros() as usize;
                    record_bit(b, &cur, &mut meets);
                    bits &= bits - 1;
                }
            }
            let rec = body_blocks[bi];
            for at in rec.first..rec.end {
                let kind = self.b.stmts[at as usize].kind;
                let check_place =
                    |place: Place, cur: &[u64], meets: &mut [u64], bad: &mut [bool]| {
                        if let Some(l) = self.root_local(frame, place)
                            && (l as usize) < n_locals
                            && bit_of[l as usize] != NONE
                        {
                            let b = bit_of[l as usize] as usize;
                            if !has_bit(cur, b) {
                                bad[group_of_bit[b] as usize] = true;
                            } else {
                                record_bit(b, cur, meets);
                            }
                        }
                    };
                let check_late_val = |v: u32, cur: &[u64], meets: &mut [u64], bad: &mut [bool]| {
                    for &b in &late_bits[v as usize] {
                        let b = b as usize;
                        if !has_bit(cur, b) {
                            bad[group_of_bit[b] as usize] = true;
                        } else {
                            record_bit(b, cur, meets);
                        }
                    }
                };
                match kind {
                    StmtKind::Live(l) => {
                        if (l as usize) < n_locals && bit_of[l as usize] != NONE {
                            let b = bit_of[l as usize] as usize;
                            set_bit(&mut cur, b);
                            record_bit(b, &cur, &mut meets);
                        }
                    }
                    StmtKind::Dead(l) => {
                        if (l as usize) < n_locals && bit_of[l as usize] != NONE {
                            let b = bit_of[l as usize] as usize;
                            record_bit(b, &cur, &mut meets);
                            clear_bit(&mut cur, b);
                        }
                    }
                    StmtKind::EndStorage { first, last } => {
                        let mut local = last;
                        while local != NONE {
                            if (local as usize) < n_locals && bit_of[local as usize] != NONE {
                                let b = bit_of[local as usize] as usize;
                                record_bit(b, &cur, &mut meets);
                                clear_bit(&mut cur, b);
                            }
                            if local == first {
                                break;
                            }
                            local = self.b.locals[frame.locals + local as usize].parent;
                        }
                    }
                    StmtKind::Value(v) if self.f.unused[v as usize] || self.late(v) => {}
                    StmtKind::Value(v) => {
                        let home = self.f.direct.home[v as usize];
                        if (home as usize) < n_locals && bit_of[home as usize] != NONE {
                            let b = bit_of[home as usize] as usize;
                            set_bit(&mut cur, b);
                            record_bit(b, &cur, &mut meets);
                        }
                        match self.b.values[frame.values + v as usize].rvalue {
                            Rvalue::Read(p)
                            | Rvalue::Borrow(p)
                            | Rvalue::IsVariant { place: p, .. }
                            | Rvalue::TextEq { place: p, .. }
                            | Rvalue::Len(p)
                            | Rvalue::Validate(p) => {
                                check_place(p, &cur, &mut meets, &mut bad_group);
                            }
                            Rvalue::Constrain(op)
                            | Rvalue::Unary { operand: op, .. }
                            | Rvalue::Cast { value: op, .. }
                            | Rvalue::Repeat(op) => {
                                check_late_val(op, &cur, &mut meets, &mut bad_group);
                            }
                            Rvalue::Binary { left, right, .. } => {
                                check_late_val(left, &cur, &mut meets, &mut bad_group);
                                check_late_val(right, &cur, &mut meets, &mut bad_group);
                            }
                            Rvalue::Aggregate { args, .. } => {
                                for &arg in self.args_of(args) {
                                    check_late_val(arg, &cur, &mut meets, &mut bad_group);
                                }
                            }
                            Rvalue::Call { callee, args, .. } => {
                                check_late_val(callee, &cur, &mut meets, &mut bad_group);
                                for &arg in self.args_of(args) {
                                    check_late_val(arg, &cur, &mut meets, &mut bad_group);
                                }
                            }
                            Rvalue::Unit
                            | Rvalue::Scalar(_)
                            | Rvalue::Function(_)
                            | Rvalue::Constant(_)
                            | Rvalue::Assoc { .. }
                            | Rvalue::Reify(_)
                            | Rvalue::Asm(_)
                            | Rvalue::Text(_)
                            | Rvalue::Resumed => {}
                        }
                    }
                    StmtKind::Store { place, value } => {
                        check_place(place, &cur, &mut meets, &mut bad_group);
                        check_late_val(value, &cur, &mut meets, &mut bad_group);
                    }
                    StmtKind::Drop { place, .. } => {
                        check_place(place, &cur, &mut meets, &mut bad_group);
                    }
                    StmtKind::Project(p) | StmtKind::Select { proj: p, .. } => {
                        check_place(Place::Projection(p), &cur, &mut meets, &mut bad_group);
                    }
                    StmtKind::BindView(view_at) => {
                        let place = self.b.view_binds[view_at as usize].place;
                        check_place(place, &cur, &mut meets, &mut bad_group);
                    }
                    StmtKind::Mention(_)
                    | StmtKind::FakeRead(_)
                    | StmtKind::GuardStart
                    | StmtKind::GuardSuccess { .. } => {}
                }
            }
            if let BodyTerm::Return(v) = rec.term {
                for &b in &late_bits[v as usize] {
                    let b = b as usize;
                    if !has_bit(&cur, b) {
                        bad_group[group_of_bit[b] as usize] = true;
                    } else {
                        record_bit(b, &cur, &mut meets);
                    }
                }
            }
        }

        // 9. Project bit interference onto groups and color largest-first.
        let n_groups = groups.len();
        let g_words = n_groups.div_ceil(64);
        let mut g_meets = vec![0u64; n_groups * g_words];
        for b in 0..n_bits {
            let ga = group_of_bit[b] as usize;
            set_bit(&mut g_meets[ga * g_words..(ga + 1) * g_words], ga);
            for w in 0..words {
                let mut bits = meets[b * words + w];
                while bits != 0 {
                    let other = w * 64 + bits.trailing_zeros() as usize;
                    if other < n_bits {
                        let gb = group_of_bit[other] as usize;
                        if ga != gb {
                            set_bit(&mut g_meets[ga * g_words..(ga + 1) * g_words], gb);
                            set_bit(&mut g_meets[gb * g_words..(gb + 1) * g_words], ga);
                        }
                    }
                    bits &= bits - 1;
                }
            }
        }

        let mut colors: Vec<u64> = Vec::new();
        let mut color_size: Vec<u64> = Vec::new();
        let mut color_align: Vec<u32> = Vec::new();
        let mut color_count: Vec<u32> = Vec::new();
        let mut group_color = vec![NONE; n_groups];
        let mut any_shared = false;
        for gi in 0..n_groups {
            if bad_group[gi] {
                continue;
            }
            let row = &g_meets[gi * g_words..(gi + 1) * g_words];
            let mut chosen = None;
            for ci in 0..color_size.len() {
                let held = &colors[ci * g_words..(ci + 1) * g_words];
                if held.iter().zip(row.iter()).all(|(&a, &b)| (a & b) == 0) {
                    chosen = Some(ci);
                    break;
                }
            }
            let ci = match chosen {
                Some(ci) => {
                    any_shared = true;
                    ci
                }
                None => {
                    let ci = color_size.len();
                    colors.resize((ci + 1) * g_words, 0);
                    color_size.push(0);
                    color_align.push(1);
                    color_count.push(0);
                    ci
                }
            };
            set_bit(&mut colors[ci * g_words..(ci + 1) * g_words], gi);
            color_size[ci] = color_size[ci].max(groups[gi].size);
            color_align[ci] = color_align[ci].max(groups[gi].align);
            color_count[ci] += 1;
            group_color[gi] = ci as u32;
        }
        if !any_shared {
            return Ok(Vec::new());
        }

        let mut color_slot = vec![NONE; color_size.len()];
        for (ci, slot) in color_slot.iter_mut().enumerate() {
            if color_count[ci] >= 2 {
                *slot = self.obj_slot(color_size[ci], color_align[ci]);
            }
        }
        let mut result = vec![NONE; n_locals];
        for (gi, g) in groups.iter().enumerate() {
            let ci = group_color[gi];
            if ci != NONE && color_slot[ci as usize] != NONE {
                result[g.root as usize] = color_slot[ci as usize];
            }
        }
        Ok(result)
    }

    fn step_storage_liveness(&self, frame: Frame, kind: StmtKind, bit_of: &[u32], cur: &mut [u64]) {
        match kind {
            StmtKind::Live(l) => {
                if (l as usize) < bit_of.len() && bit_of[l as usize] != NONE {
                    set_bit(cur, bit_of[l as usize] as usize);
                }
            }
            StmtKind::Dead(l) => {
                if (l as usize) < bit_of.len() && bit_of[l as usize] != NONE {
                    clear_bit(cur, bit_of[l as usize] as usize);
                }
            }
            StmtKind::EndStorage { first, last } => {
                let mut local = last;
                while local != NONE {
                    if (local as usize) < bit_of.len() && bit_of[local as usize] != NONE {
                        clear_bit(cur, bit_of[local as usize] as usize);
                    }
                    if local == first {
                        break;
                    }
                    local = self.b.locals[frame.locals + local as usize].parent;
                }
            }
            StmtKind::Value(v) if !self.f.unused[v as usize] && !self.late(v) => {
                let home = self.f.direct.home[v as usize];
                if (home as usize) < bit_of.len() && bit_of[home as usize] != NONE {
                    set_bit(cur, bit_of[home as usize] as usize);
                }
            }
            _ => {}
        }
    }
}
