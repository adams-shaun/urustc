//! Loops whose passes are all known.
//!
//! A search for the lowest set bit of a constant is a loop in the source and a
//! number in the program. Such a loop starts from constants, and each branch
//! that it takes follows from them. It is run here once. Its entry then leads
//! to where it ends, with the values that it ends with.

use super::super::loop_unrolling_cpp::{EMPTY_CONSTANT, fold_instruction};
use super::super::scalar_fold_h::literal_constant;
use super::*;

/// The instructions of a loop that are run before it is left as it is.
const RUN_INSTRUCTIONS: u32 = 1024;
/// The values that a run keeps. A loop with more of them is left as it is.
const RUN_VALUES: usize = 64;

/// A value of the loop at one point of the run.
#[derive(Clone, Copy)]
enum Known {
    Constant(Constant),
    /// It is this value from before the loop.
    Before(Value),
}

struct Run<'a> {
    body: &'a FunctionBody,
    block_of: &'a [BlockId],
    forest: &'a LoopForest,
    lp: u32,
    values: Vec<(TempId, Known)>,
}

impl Run<'_> {
    fn known(&self, v: Value) -> Option<Known> {
        let mut constant = EMPTY_CONSTANT;
        if literal_constant(self.body, v, &mut constant) {
            return Some(Known::Constant(constant));
        }
        if !v.is(ValueKind::Temp) {
            return (!v.is(ValueKind::None)).then_some(Known::Before(v));
        }
        if let Some((_, known)) = self.values.iter().find(|(temp, _)| *temp == v.index) {
            return Some(*known);
        }
        (!self.defines(v.index)).then_some(Known::Before(v))
    }

    /// Whether the loop defines `temp`.
    fn defines(&self, temp: TempId) -> bool {
        let def = self.body.temps[temp as usize].def;
        temp >= self.body.parameter_count
            && def != kNoId
            && (self.block_of.get(def as usize))
                .is_none_or(|&b| b == kNoId || in_loop(self.forest, self.lp, b))
    }

    fn constant(&self, v: Value) -> Option<Constant> {
        match self.known(v)? {
            Known::Constant(constant) => Some(constant),
            Known::Before(_) => None,
        }
    }

    /// Notes what `temp` is now. Whether the run may go on.
    fn set(&mut self, temp: TempId, known: Option<Known>) -> bool {
        let at = self.values.iter().position(|(t, _)| *t == temp);
        match (at, known) {
            (Some(at), Some(known)) => self.values[at].1 = known,
            (Some(at), None) => drop(self.values.swap_remove(at)),
            (None, Some(known)) => self.values.push((temp, known)),
            (None, None) => {}
        }
        self.values.len() <= RUN_VALUES
    }

    fn result(&self, inst: &Instruction) -> Result<Option<Known>, BadAlloc> {
        let operand = |k: usize| self.constant(inst.ops[k]);
        let (a, b) = match inst.op {
            Opcode::Select => {
                let chosen = operand(0).map(|test| inst.ops[if truth(&test) { 1 } else { 2 }]);
                return Ok(chosen.and_then(|v| self.known(v)));
            }
            Opcode::Compare | Opcode::Binary => (operand(0), operand(1)),
            Opcode::Unary | Opcode::Convert | Opcode::Copy => (operand(0), Some(EMPTY_CONSTANT)),
            _ => return Ok(None),
        };
        let mut out = EMPTY_CONSTANT;
        Ok(match (a, b) {
            (Some(a), Some(b)) if fold_instruction(inst, &a, &b, &mut out)? => {
                Some(Known::Constant(out))
            }
            _ => None,
        })
    }

    /// Runs the loop from its entry `from`. The edge that leaves it.
    fn run(&mut self, from: BlockId) -> Result<Option<(BlockId, BlockId)>, BadAlloc> {
        let body = self.body;
        let (mut from, mut at) = (from, self.forest.loops[self.lp as usize].header);
        let mut joined = Vec::new();
        let mut left = RUN_INSTRUCTIONS;
        while in_loop(self.forest, self.lp, at) {
            // The phis of a block read what the others were before it.
            joined.clear();
            let mut i = body.blocks[at as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let phi = &body.instructions[i as usize];
                let Some(known) = self.known(phi_incoming(body, phi, from)) else {
                    return Ok(None);
                };
                joined.push((phi.result, known));
                i = phi.next;
            }
            for &(temp, known) in &joined {
                if !self.set(temp, Some(known)) {
                    return Ok(None);
                }
            }
            let next = loop {
                let Some(inst) = body.instructions.get(i as usize) else {
                    return Ok(None);
                };
                left -= 1;
                match inst.op {
                    _ if left == 0 => return Ok(None),
                    Opcode::Jump => break inst.ops[0].index,
                    Opcode::Branch => match self.constant(inst.ops[0]) {
                        Some(test) => break inst.ops[if truth(&test) { 1 } else { 2 }].index,
                        None => return Ok(None),
                    },
                    _ if !is_pure(inst) || inst.result == kNoId => return Ok(None),
                    _ => {
                        let known = self.result(inst)?;
                        if !self.set(inst.result, known) {
                            return Ok(None);
                        }
                    }
                }
                i = inst.next;
            };
            (from, at) = (at, next);
        }
        Ok(Some((from, at)))
    }
}

fn truth(test: &Constant) -> bool {
    (test.bits.low | test.bits.high) != 0
}

impl LoopPass<'_, '_> {
    /// Whether loop `lp` was run and is gone.
    pub(super) fn run_known_loop(&mut self, lp: u32) -> Result<bool, BadAlloc> {
        let Some((entry, exit, values)) = self.known_end(lp)? else {
            return Ok(false);
        };
        let body = &mut *self.c.body;
        let mut ends = Vec::new();
        for (temp, known) in values {
            let end = match known {
                Known::Before(v) => v,
                Known::Constant(c) => literal_value(body, c.kind, c.float_kind, c.bits)?,
            };
            vector::push(&mut ends, (temp, end))?;
        }
        let end = |v: Value| {
            let known = |(temp, _): &&(TempId, Value)| v == Value::temp(*temp);
            ends.iter().find(known).map_or(v, |&(_, end)| end)
        };
        let header = self.forest.loops[lp as usize].header;
        let mut i = body.blocks[exit.1 as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            let row = phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize;
            let mut pairs = sequence::copy(&body.operands[row])?;
            vector::push(&mut pairs, Value::block(entry))?;
            vector::push(&mut pairs, phi_incoming(body, &phi, exit.0))?;
            let first = append_operands(body, &pairs, pairs.len() as u32)?;
            let phi = &mut body.instructions[i as usize];
            (phi.extra_first, phi.extra_count) = (first, pairs.len() as u32);
            i = phi.next;
        }
        let last = body.blocks[entry as usize].last;
        redirect_successors(body, last, header, exit.1);
        for &b in &self.forest.loops[lp as usize].blocks {
            for edges in [&self.c.cfg.succ, &self.c.cfg.handler] {
                let row = edges.offsets()[b as usize]..edges.offsets()[b as usize + 1];
                for &to in &edges.targets()[row.start as usize..row.end as usize] {
                    if !in_loop(&self.forest, lp, to) {
                        remove_phi_incoming(body, to, b);
                    }
                }
            }
        }
        let forest = &self.forest;
        body.layout.retain(|&b| !in_loop(forest, lp, b));
        for at in 0..body.layout.len() {
            let mut i = body.blocks[body.layout[at] as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                for_each_operand_mut(&mut body.operands, inst, |v| {
                    *v = end(*v);
                    Ok::<_, BadAlloc>(())
                })?;
                i = inst.next;
            }
        }
        Ok(true)
    }

    /// The entry of loop `lp`, the edge that leaves it and the values of it
    /// that are read behind it, if all of that is known.
    #[allow(clippy::type_complexity)]
    fn known_end(
        &self,
        lp: u32,
    ) -> Result<Option<(BlockId, (BlockId, BlockId), Vec<(TempId, Known)>)>, BadAlloc> {
        let (body, cfg) = (self.body(), &self.c.cfg);
        let header = self.forest.loops[lp as usize].header;
        // Most loops are done here: they count from what a caller gave.
        let preds = |b: BlockId| {
            let row = cfg.pred.offsets()[b as usize]..cfg.pred.offsets()[b as usize + 1];
            &cfg.pred.targets()[row.start as usize..row.end as usize]
        };
        let mut entries = (preds(header).iter()).filter(|&&p| !in_loop(&self.forest, lp, p));
        let (Some(&entry), None) = (entries.next(), entries.next()) else {
            return Ok(None);
        };
        let first = &body.instructions[body.blocks[header as usize].first as usize];
        let way = body.instructions[body.blocks[entry as usize].last as usize].op;
        if first.op != Opcode::Phi
            || !phi_incoming(body, first, entry).is_literal()
            || !matches!(way, Opcode::Jump | Opcode::Branch | Opcode::Switch)
            || !body.code_labels.is_empty()
        {
            return Ok(None);
        }
        let mut run = Run {
            body,
            block_of: &self.c.block_of,
            forest: &self.forest,
            lp,
            values: Vec::new(),
        };
        let Some(exit) = run.run(entry)? else {
            return Ok(None);
        };
        if preds(exit.1).contains(&entry) {
            return Ok(None);
        }
        let mut read = Vec::new();
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId && !in_loop(&self.forest, lp, b) {
                let inst = &body.instructions[i as usize];
                let mut known = true;
                let mut reads = |v: Value| {
                    if v.is(ValueKind::Temp) && run.defines(v.index) {
                        match run.known(v) {
                            Some(end) => read.push((v.index, end)),
                            None => known = false,
                        }
                    }
                };
                inst.ops.iter().for_each(|&v| reads(v));
                let row = inst.extra_first as usize..(inst.extra_first + inst.extra_count) as usize;
                for (k, &v) in body.operands[row.clone()].iter().enumerate() {
                    // A phi reads what one of the loop's other exits brings no more.
                    let from = |k: usize| body.operands[row.start + k - 1].index;
                    let gone = inst.op == Opcode::Phi
                        && k % 2 == 1
                        && in_loop(&self.forest, lp, from(k))
                        && (from(k), b) != exit;
                    if !gone {
                        reads(v);
                    }
                }
                if !known {
                    return Ok(None);
                }
                i = inst.next;
            }
        }
        read.sort_unstable_by_key(|&(temp, _)| temp);
        read.dedup_by_key(|(temp, _)| *temp);
        Ok(Some((entry, exit, read)))
    }
}
