//! Locals that a value is copied between, joined to one.
//!
//! A block's end stores the values of the next one's phis. A value made for
//! its phi alone, and a phi that goes on to another, need no local of their
//! own, unless both hold something that is read later at the same time.

use super::{
    wasm_local_lifetimes_cpp::{Accesses, Graph, Leaving, Life, local_op, none},
    wasm_mir_h::{Function, Instruction, Op, ValueType, block_type},
    wasm_module_h::Module,
    wasm_operand_stack::stack_effect,
};
use crate::compat::{BadAlloc, vector};

/// How far apart a copy's read and its store may be: a block's copies are
/// all read before the first is stored.
const WINDOW: usize = 64;

/// The most places that name the locals of one group.
const LARGEST: usize = 4096;

/// A read of one local whose value another one stores.
#[derive(Clone, Copy)]
struct Copy {
    read: u32,
    store: u32,
    depth: u32,
}

/// The read whose value the instruction at `store` takes from the stack.
fn copied_read(function: &Function, module: &Module, store: usize) -> Option<usize> {
    let mut above = 0u32;
    for at in (store.saturating_sub(WINDOW)..store).rev() {
        let inst = &function.instructions[at];
        let (takes, leaves) = stack_effect(function, module, inst)?;
        if above < leaves {
            return (inst.op == Op::LocalGet).then_some(at);
        }
        above = above - leaves + takes;
    }
    None
}

/// Locals that share a place: where they are named, and the blocks at whose
/// end one of them still has a reader.
#[derive(Default)]
struct Group {
    places: Vec<u32>,
    leaving: Vec<u32>,
}

fn merged(a: &[u32], b: &[u32]) -> Result<Vec<u32>, BadAlloc> {
    let mut all = Vec::new();
    vector::reserve(&mut all, a.len() + b.len())?;
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        let first = j == b.len() || (i < a.len() && a[i] <= b[j]);
        let next = if first { a[i] } else { b[j] };
        i += usize::from(i < a.len() && a[i] == next);
        j += usize::from(j < b.len() && b[j] == next);
        all.push(next);
    }
    Ok(all)
}

struct Joiner<'a> {
    function: &'a Function,
    graph: &'a Graph,
    accesses: &'a Accesses,
    leaving: &'a Leaving,
    /// The read whose value each store copies.
    reads: Vec<u32>,
    parents: Vec<u32>,
    /// What each group of several has, by its first local.
    groups: Vec<Option<Box<Group>>>,
}

impl Joiner<'_> {
    fn named(&self, at: u32) -> u32 {
        let inst = &self.function.instructions[at as usize];
        self.function.operands[inst.operands.first as usize] as u32
    }

    fn group_of(&mut self, local: u32) -> u32 {
        let mut root = local;
        while self.parents[root as usize] != root {
            root = self.parents[root as usize];
        }
        let mut at = local;
        while at != root {
            at = std::mem::replace(&mut self.parents[at as usize], root);
        }
        root
    }

    fn places(&self, group: u32) -> &[u32] {
        match &self.groups[group as usize] {
            Some(all) => &all.places,
            None => self.accesses.of(group),
        }
    }

    fn leaves(&self, group: u32) -> &[u32] {
        match &self.groups[group as usize] {
            Some(all) => &all.leaving,
            None => self.leaving.of(group),
        }
    }

    fn reads_at(&self, at: u32) -> bool {
        self.function.instructions[at as usize].op == Op::LocalGet
    }

    /// Whether the value that `group` holds after `at` is read again.
    fn wanted_after(&self, group: u32, at: u32) -> bool {
        let block = self.graph.block[at as usize];
        let places = self.places(group);
        match places.get(places.partition_point(|&place| place <= at)) {
            Some(&next) if self.graph.block[next as usize] == block => self.reads_at(next),
            _ => self.leaves(group).binary_search(&block).is_ok(),
        }
    }

    /// Whether `group` is stored to between two places.
    fn stored_between(&self, group: u32, after: u32, before: u32) -> bool {
        let places = self.places(group);
        places[places.partition_point(|&place| place <= after)..]
            .iter()
            .take_while(|&&place| place < before)
            .any(|&place| !self.reads_at(place))
    }

    /// Whether a store to `a` would lose a value of `b` that is wanted.
    fn overwrites(&mut self, a: u32, b: u32) -> bool {
        for i in 0..self.places(a).len() {
            let at = self.places(a)[i];
            if self.reads_at(at) || !self.wanted_after(b, at) {
                continue;
            }
            // The same value is no loss.
            let read = self.reads[at as usize];
            if read == none || {
                let from = self.named(read);
                self.group_of(from) != b || self.stored_between(b, read, at)
            } {
                return true;
            }
        }
        false
    }

    fn join(&mut self, a: u32, b: u32) -> Result<bool, BadAlloc> {
        let parameters = self.function.parameter_count;
        let (into, from) = (a.min(b), a.max(b));
        let locals = &self.function.locals;
        if locals[a as usize] != locals[b as usize]
            || from < parameters
            || self.places(a).len() + self.places(b).len() > LARGEST
            // A parameter has a value from the start.
            || (into < parameters && self.leaves_entry(from))
            || self.overwrites(a, b)
            || self.overwrites(b, a)
        {
            return Ok(false);
        }
        let group = Group {
            places: merged(self.places(a), self.places(b))?,
            leaving: merged(self.leaves(a), self.leaves(b))?,
        };
        self.groups[from as usize] = None;
        self.groups[into as usize] = Some(Box::new(group));
        self.parents[from as usize] = into;
        Ok(true)
    }

    /// Whether anything reads what the store at `at` leaves in `group`. The
    /// `gone` instructions do not count.
    fn read_later(&self, group: u32, at: u32, gone: &[bool]) -> bool {
        let block = self.graph.block[at as usize];
        let places = self.places(group);
        let next = places[places.partition_point(|&place| place <= at)..]
            .iter()
            .take_while(|&&place| self.graph.block[place as usize] == block)
            .find(|&&place| !gone[place as usize]);
        match next {
            Some(&next) => self.reads_at(next),
            None => self.leaves(group).binary_search(&block).is_ok(),
        }
    }

    /// Whether the zero that `group` holds at the start may be read.
    fn leaves_entry(&self, group: u32) -> bool {
        match self.places(group).first() {
            Some(&first) if self.graph.block[first as usize] == 0 => self.reads_at(first),
            _ => self.leaves(group).binary_search(&0).is_ok(),
        }
    }
}

/// A conditional branch at `test` over an arm of copies that ends in a branch.
#[derive(Clone, Copy)]
struct Skip {
    test: u32,
    leave: u32,
}

/// The most values that an arm copies for its branch to go into one with the
/// test.
const EARLY: u32 = 4;

impl Joiner<'_> {
    /// The end of the arm of copies after the test at `test`, if the way past
    /// it wants nothing that they overwrite. The arm has at most `most` copies.
    fn copies_to_leave(&mut self, test: usize, most: u32, gone: &[bool]) -> Option<usize> {
        let block = self.graph.block[test];
        let (mut height, mut stores) = (0u32, 0);
        for at in test + 1..(test + 1 + WINDOW).min(gone.len()) {
            if gone[at] {
                continue;
            }
            let inst = &self.function.instructions[at];
            match inst.op {
                Op::LocalGet | Op::I32Const | Op::I64Const | Op::F32Const | Op::F64Const => {
                    height += 1;
                }
                Op::LocalSet if height != 0 && stores < most => {
                    let local = self.named(at as u32);
                    let group = self.group_of(local);
                    if self.leaves(group).binary_search(&block).is_ok() {
                        return None;
                    }
                    height -= 1;
                    stores += 1;
                }
                Op::Br if height == 0 => return Some(at),
                _ => return None,
            }
        }
        None
    }

    /// The tests whose branch over some copies can be the branch after them.
    fn skips(&mut self, gone: &[bool]) -> Result<Vec<Skip>, BadAlloc> {
        let mut found = Vec::new();
        let mut open = Vec::new();
        let mut loops = 0;
        for test in 0..gone.len() {
            let inst = &self.function.instructions[test];
            let operand = |inst: &Instruction| self.function.operands[inst.operands.first as usize];
            let own = match inst.op {
                Op::Block | Op::Loop | Op::TryTable => {
                    vector::push(&mut open, inst.op)?;
                    loops += u32::from(inst.op == Op::Loop);
                    continue;
                }
                Op::End => {
                    loops -= u32::from(open.pop() == Some(Op::Loop));
                    continue;
                }
                Op::If => {
                    vector::push(&mut open, inst.op)?;
                    operand(inst) == block_type(ValueType::Void)
                }
                Op::BrIf => operand(inst) == 0 && !matches!(open.last(), None | Some(&Op::Loop)),
                _ => continue,
            };
            let arm = inst.op == Op::If;
            if !own {
                continue;
            }
            // In a loop, the way past the copies may be the one that is taken.
            let most = if loops != 0 { 0 } else { EARLY };
            let Some(leave) = self.copies_to_leave(test, most, gone) else {
                continue;
            };
            let after = self
                .function
                .instructions
                .get(leave + 1)
                .map(|inst| inst.op);
            let to = self.named(leave as u32);
            if to != 0 && (after == Some(Op::End) || (after == Some(Op::Else) && !arm)) {
                let skip = Skip {
                    test: test as u32,
                    leave: leave as u32,
                };
                vector::push(&mut found, skip)?;
            }
        }
        Ok(found)
    }
}

/// Makes each of `skips` one conditional branch behind the copies.
fn leave_after_copies(function: &mut Function, skips: &[Skip]) {
    for skip in skips {
        let (test, leave) = (skip.test as usize, skip.leave as usize);
        if function.instructions[test].op == Op::If {
            function.instructions[test].op = Op::Nop;
            function.instructions[leave + 1].op = Op::Nop;
            let to = function.instructions[leave].operands.first as usize;
            function.operands[to] -= 1;
        } else {
            function.instructions[test].op = Op::I32Eqz;
        }
        function.instructions[test].operands.count = 0;
        function.instructions[leave].op = Op::BrIf;
    }
}

/// Joins the locals that values are copied between, those in the innermost
/// loops first, and drops the copies and the stores that nothing reads then.
/// What is dropped is a `Nop`.
pub(super) fn join_copies(
    function: &mut Function,
    module: &Module,
    (graph, accesses, leaving): (&Graph, &Accesses, &Leaving),
    lives: &mut [Life],
) -> Result<(), BadAlloc> {
    let count = function.instructions.len();
    let mut copies = Vec::new();
    let mut reads = Vec::new();
    vector::assign(&mut reads, count, none)?;
    let mut open = Vec::new();
    let mut depth = 0u32;
    for at in 0..count {
        match function.instructions[at].op {
            Op::Loop => {
                depth += 1;
                vector::push(&mut open, true)?;
            }
            Op::Block | Op::If | Op::TryTable => vector::push(&mut open, false)?,
            Op::End => depth -= u32::from(open.pop() == Some(true)),
            Op::LocalSet | Op::LocalTee => {
                if let Some(read) = copied_read(function, module, at) {
                    reads[at] = read as u32;
                    let copy = Copy {
                        read: read as u32,
                        store: at as u32,
                        depth,
                    };
                    vector::push(&mut copies, copy)?;
                }
            }
            _ => {}
        }
    }
    copies.sort_by_key(|copy| std::cmp::Reverse(copy.depth));
    let mut groups = Vec::new();
    vector::resize_default(&mut groups, function.locals.len())?;
    let mut joiner = Joiner {
        function,
        graph,
        accesses,
        leaving,
        reads,
        parents: (0..function.locals.len() as u32).collect(),
        groups,
    };
    let mut gone = Vec::new();
    for copy in &copies {
        let (from, to) = (joiner.named(copy.read), joiner.named(copy.store));
        let (from, to) = (joiner.group_of(from), joiner.group_of(to));
        if from == to || joiner.join(from, to)? {
            vector::push(&mut gone, *copy)?;
        }
    }
    gone.retain(|copy| {
        let to = joiner.named(copy.store);
        let to = joiner.group_of(to);
        !joiner.stored_between(to, copy.read, copy.store)
    });
    for local in 0..lives.len() as u32 {
        let group = joiner.group_of(local);
        if group != local {
            let life = std::mem::replace(&mut lives[local as usize].first, none);
            let last = lives[local as usize].last;
            let whole = &mut lives[group as usize];
            whole.first = whole.first.min(life);
            whole.last = whole.last.max(last);
        }
    }
    let mut dropped = Vec::new();
    vector::assign(&mut dropped, count, false)?;
    for copy in &gone {
        dropped[copy.store as usize] = true;
        // What goes on on the stack still needs the read.
        dropped[copy.read as usize] = function.instructions[copy.store as usize].op == Op::LocalSet;
    }
    let mut unread = Vec::new();
    for at in 0..count as u32 {
        let op = function.instructions[at as usize].op;
        if (op == Op::LocalSet || op == Op::LocalTee) && !dropped[at as usize] {
            let local = joiner.named(at);
            let group = joiner.group_of(local);
            if !joiner.read_later(group, at, &dropped) {
                vector::push(&mut unread, at)?;
            }
        }
    }
    let skips = joiner.skips(&dropped)?;
    let mut parents = std::mem::take(&mut joiner.parents);
    for local in 0..parents.len() {
        // A group's first local comes before the others.
        parents[local] = parents[parents[local] as usize];
    }
    for inst in &function.instructions {
        if local_op(inst.op) {
            let operand = &mut function.operands[inst.operands.first as usize];
            *operand = parents[*operand as usize].into();
        }
    }
    for (inst, gone) in function.instructions.iter_mut().zip(dropped) {
        if gone {
            inst.op = Op::Nop;
        }
    }
    for at in unread {
        let inst = &mut function.instructions[at as usize];
        inst.op = match inst.op {
            Op::LocalSet => Op::Drop,
            _ => Op::Nop,
        };
        inst.operands.count = 0;
    }
    leave_after_copies(function, &skips);
    Ok(())
}
