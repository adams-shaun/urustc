//! Comparisons side by side, where `and` or `or` joins their outcomes.
//!
//! Arm compares under a condition: `ccmp` compares if the flags say that the
//! outcome is still open, and otherwise sets the flags as if it had compared
//! with the known outcome. So a chain of comparisons needs no register for a
//! truth value, as long as nothing else changes the flags. The code generator
//! does this for comparisons that follow each other. Here they are moved down
//! to where they are joined, and past the reads of memory in between.

use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h::is_aarch64;
use crate::compat::{BadAlloc, vector};

pub static JOIN_COMPARES: PassFunction = PassFunction { run: join_compares };

/// How far up from the join a comparison is looked for.
const kReach: usize = 24;
/// The most joins in one chain.
const kJoins: u32 = 8;

/// The two truth values that `inst` joins: with `and` or `or`, or as the choice
/// between one of them and a known outcome.
fn joined_sides(body: &FunctionBody, inst: &Instruction) -> Option<[Value; 2]> {
    let [a, b, c] = inst.ops;
    let known = |v: Value| {
        v.is(ValueKind::Integer) && {
            let bits = body.literals[v.index as usize];
            bits.low <= 1 && bits.high == 0
        }
    };
    let sides = match inst.op {
        Opcode::Binary if inst.sub == BinaryOp::And.0 || inst.sub == BinaryOp::Or.0 => [a, b],
        Opcode::Select if inst.r#type.kind() == TypeKind::I1 && known(c) => [a, b],
        Opcode::Select if inst.r#type.kind() == TypeKind::I1 && known(b) => [a, c],
        _ => return None,
    };
    (inst.r#type.is_integer() && sides.iter().all(|v| v.is(ValueKind::Temp))).then_some(sides)
}

struct Joiner<'a> {
    body: &'a mut FunctionBody,
    uses: &'a [u32],
    block_of: &'a [BlockId],
    order: Vec<InstId>,
    chain: Vec<InstId>,
}

impl Joiner<'_> {
    /// What defines `v`, if it is in `block` and nothing else reads it.
    fn only_read_here(&self, v: Value, block: BlockId) -> Option<InstId> {
        let def = (v.is(ValueKind::Temp) && self.uses[v.index as usize] == 1)
            .then(|| self.body.temps[v.index as usize].def)?;
        (def != kNoId && self.block_of[def as usize] == block).then_some(def)
    }

    /// Whether `ccmp` can do this comparison after another one.
    fn can_follow(&self, id: InstId) -> bool {
        let test = &self.body.instructions[id as usize];
        let bits = integer_bits(test.r#type.kind());
        let signed =
            (ComparePredicate::Lt..=ComparePredicate::Ge).contains(&ComparePredicate(test.sub));
        let as_compared = |v: &Value| {
            !v.is(ValueKind::Temp) || self.body.temps[v.index as usize].r#type == test.r#type
        };
        test.ops[0].is(ValueKind::Temp)
            && (test.ops[1].is(ValueKind::Temp) || test.ops[1].is(ValueKind::Integer))
            && !(test.r#type.is_integer()
                && bits < 32
                && (signed || !test.ops[..2].iter().all(as_compared)))
    }

    /// A comparison of `v`, with its conversion to another type.
    fn comparison(&self, v: Value, block: BlockId) -> Option<(InstId, Option<InstId>)> {
        let mut id = self.only_read_here(v, block)?;
        let mut cast = None;
        let inst = &self.body.instructions[id as usize];
        if inst.op == Opcode::Convert && inst.sub == ConvertOp::Trunc.0 && inst.r#type.is_integer()
        {
            cast = Some(id);
            id = self.only_read_here(inst.ops[0], block)?;
        }
        let test = &self.body.instructions[id as usize];
        let fits = test.op == Opcode::Compare
            && (test.r#type.is_pointer()
                || test.r#type.is_integer() && integer_bits(test.r#type.kind()) <= 64)
            && !test.ops[..2].iter().any(|v| v.is(ValueKind::Symbol));
        fits.then_some((id, cast))
    }

    /// Adds the chain that `join` ends to `self.chain`, in the order that the
    /// code generator reads.
    fn collect(&mut self, join: InstId, block: BlockId, joins: u32) -> Result<bool, BadAlloc> {
        let Some(sides) = joined_sides(self.body, &self.body.instructions[join as usize]) else {
            return Ok(false);
        };
        let tests = sides.map(|v| self.comparison(v, block));
        let last = match tests {
            [_, Some((id, _))] if self.can_follow(id) => 1,
            [Some((id, _)), _] if self.can_follow(id) => 0,
            _ => return Ok(false),
        };
        if let Some((id, cast)) = tests[1 - last] {
            vector::push(&mut self.chain, id)?;
            if let Some(cast) = cast {
                vector::push(&mut self.chain, cast)?;
            }
        } else {
            let Some(inner) = self.only_read_here(sides[1 - last], block) else {
                return Ok(false);
            };
            if joins == 1 || !self.collect(inner, block, joins - 1)? {
                return Ok(false);
            }
        }
        if let Some((id, cast)) = tests[last] {
            vector::push(&mut self.chain, id)?;
            if let Some(cast) = cast {
                vector::push(&mut self.chain, cast)?;
            }
        }
        vector::push(&mut self.chain, join)?;
        Ok(true)
    }

    /// Moves `self.chain` down to its last instruction, or to the branch that
    /// reads it.
    fn place(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        let body = &mut *self.body;
        self.order.clear();
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            vector::push(&mut self.order, id)?;
            id = body.instructions[id as usize].next;
        }
        let join = self.chain[self.chain.len() - 1];
        let at = |order: &[InstId], id| order.iter().position(|&x| x == id);
        let Some(mut end) = at(&self.order, join) else {
            return Ok(false);
        };
        let last = self.order.len() - 1;
        let branch = &body.instructions[self.order[last] as usize];
        let read = branch.op == Opcode::Branch
            && branch.ops[0] == Value::temp(body.instructions[join as usize].result)
            && self.uses[branch.ops[0].index as usize] == 1;
        if read && last - end <= kReach {
            end = last - 1;
        }
        let start = self
            .chain
            .iter()
            .filter_map(|&id| at(&self.order, id))
            .min();
        let start = start.unwrap_or(end);
        let between = &self.order[start..=end];
        let stays = |&id: &InstId| !self.chain.contains(&id);
        if between.len() > kReach
            || (between.iter().copied().filter(stays))
                .any(|id| body.instructions[id as usize].op == Opcode::Call)
        {
            return Ok(false);
        }
        let mut moved = Vec::new();
        for id in between.iter().copied().filter(stays) {
            vector::push(&mut moved, id)?;
        }
        for &id in &self.chain {
            vector::push(&mut moved, id)?;
        }
        if moved == self.order[start..=end] {
            return Ok(false);
        }
        self.order[start..=end].copy_from_slice(&moved);
        body.blocks[block as usize].first = self.order[0];
        for pair in self.order.windows(2) {
            body.instructions[pair[0] as usize].next = pair[1];
        }
        Ok(true)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        for k in 0..self.body.layout.len() {
            let block = self.body.layout[k];
            // The last join of a chain comes first here: a chain that was
            // moved as a whole has nothing left to move.
            let mut joins = Vec::new();
            let mut id = self.body.blocks[block as usize].first;
            while id != kNoId {
                let inst = &self.body.instructions[id as usize];
                if joined_sides(self.body, inst).is_some() {
                    vector::push(&mut joins, id)?;
                }
                id = inst.next;
            }
            let mut done = Vec::new();
            for &join in joins.iter().rev() {
                self.chain.clear();
                if done.contains(&join) || !self.collect(join, block, kJoins)? {
                    continue;
                }
                changed = self.place(block)? || changed;
                for &id in &self.chain {
                    vector::push(&mut done, id)?;
                }
            }
        }
        Ok(changed)
    }
}

fn join_compares(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !is_aarch64(context.program().target) {
        return Ok(false);
    }
    context.entry_uses_and_blocks(Some(&JOIN_COMPARES), true)?;
    Joiner {
        body: &mut context.body,
        uses: &context.uses,
        block_of: &context.block_of,
        order: Vec::new(),
        chain: Vec::new(),
    }
    .run()
}
