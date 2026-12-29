use super::function_ir_h::*;
use super::loops_cpp::{find_loops, locate};
use super::loops_h::LoopForest;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

// A floating number that one instruction needs, and others only behind a
// branch. Kept in a register for these, it takes a load of its own, a copy
// because the first instruction overwrites its operand, and the register. If
// nothing is stored in between, the blocks behind the branch load it again.
// Then every reader takes it from memory as an operand.

/// How many blocks load a number again.
const kSites: usize = 3;
/// How many blocks may lie between the two loads.
const kBetween: usize = 16;

#[derive(Clone, Copy)]
struct Site {
    block: BlockId,
    /// The instruction before the first reader.
    after: InstId,
}

struct Number {
    load: InstId,
    home: BlockId,
    /// The one reader in the same block.
    reader: InstId,
    sites: [Site; kSites],
    count: usize,
    held: bool,
}

/// Whether `inst` takes a number from memory, or overwrites it.
fn takes_from_memory(inst: &Instruction) -> bool {
    matches!(
        inst.op,
        Opcode::Binary | Opcode::Unary | Opcode::Convert | Opcode::Compare
    )
}

/// The loads of numbers whose address is the same all through the function.
fn find_numbers(
    c: &FunctionContext<'_>,
    number_of: &mut Vec<u32>,
) -> Result<Vec<Number>, BadAlloc> {
    let body = &*c.body;
    let mut numbers = Vec::new();
    for &home in &c.cfg.rpo {
        let mut i = body.blocks[home as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.op == Opcode::Load
                && matches!(inst.r#type.kind(), TypeKind::F32 | TypeKind::F64)
                && inst.flags & IF_VOLATILE.0 == 0
            {
                let at = locate(body, inst.ops[0]);
                let fixed = at.root.is(ValueKind::Slot)
                    || at.root.is(ValueKind::Temp) && at.root.index < body.parameter_count;
                if at.known && fixed {
                    if number_of.is_empty() {
                        vector::assign(number_of, body.temps.len(), kNoId)?;
                    }
                    number_of[inst.result as usize] = numbers.len() as u32;
                    let none = Site {
                        block: kNoId,
                        after: kNoId,
                    };
                    let number = Number {
                        load: i,
                        home,
                        reader: kNoId,
                        sites: [none; kSites],
                        count: 0,
                        held: false,
                    };
                    vector::push(&mut numbers, number)?;
                }
            }
            i = inst.next;
        }
    }
    Ok(numbers)
}

fn find_readers(
    c: &FunctionContext<'_>,
    number_of: &[u32],
    numbers: &mut [Number],
) -> Result<(), BadAlloc> {
    let body = &*c.body;
    for &b in &c.cfg.rpo {
        let (mut i, mut previous) = (body.blocks[b as usize].first, kNoId);
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            for_each_operand_const(body, inst, |v| {
                let number = match v.is(ValueKind::Temp) {
                    true => number_of[v.index as usize],
                    false => kNoId,
                };
                let Some(number) = numbers.get_mut(number as usize) else {
                    return Ok::<_, BadAlloc>(());
                };
                let last = number.count.wrapping_sub(1);
                if b == number.home {
                    let first = number.reader == kNoId || number.reader == i;
                    number.held |= !first || !takes_from_memory(inst);
                    number.reader = i;
                } else if number.sites.get(last).is_some_and(|site| site.block == b) {
                    // Loaded for the first reader of the block.
                } else if number.count == kSites || !takes_from_memory(inst) {
                    number.held = true;
                } else {
                    number.sites[number.count] = Site {
                        block: b,
                        after: previous,
                    };
                    number.count += 1;
                }
                Ok(())
            })?;
            previous = i;
            i = inst.next;
        }
    }
    Ok(())
}

struct Memory<'a, 'ctx> {
    c: &'a FunctionContext<'ctx>,
    /// Whether a block writes, for those that were looked at.
    writes: Vec<Option<bool>>,
    seen: Vec<BlockId>,
    work: Vec<BlockId>,
}

impl Memory<'_, '_> {
    /// Whether one of the instructions from `i` to `end` may write.
    fn written(&self, mut i: InstId, end: InstId) -> bool {
        let body = &*self.c.body;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if may_write_memory(self.c.program(), inst) {
                return true;
            }
            if i == end {
                break;
            }
            i = inst.next;
        }
        false
    }

    /// Whether the number is still in memory where `site` needs it, on every
    /// way that leads there.
    fn keeps(&mut self, number: &Number, site: Site) -> Result<bool, BadAlloc> {
        let (body, cfg) = (&*self.c.body, &self.c.cfg);
        let first = body.blocks[site.block as usize].first;
        if self.written(number.load, kNoId)
            || site.after != kNoId && self.written(first, site.after)
        {
            return Ok(false);
        }
        self.seen.clear();
        self.work.clear();
        vector::push(&mut self.work, site.block)?;
        while let Some(b) = self.work.pop() {
            let first = cfg.pred.offsets()[b as usize] as usize;
            for &from in &cfg.pred.targets()[first..first + cfg.pred_count(b) as usize] {
                if from == number.home || self.seen.contains(&from) {
                    continue;
                }
                if self.seen.len() == kBetween {
                    return Ok(false);
                }
                let writes = match self.writes[from as usize] {
                    Some(writes) => writes,
                    None => self.written(body.blocks[from as usize].first, kNoId),
                };
                self.writes[from as usize] = Some(writes);
                if writes {
                    return Ok(false);
                }
                vector::push(&mut self.seen, from)?;
                vector::push(&mut self.work, from)?;
            }
        }
        Ok(true)
    }
}

fn load_again(body: &mut FunctionBody, load: InstId, site: Site) -> Result<(), BadAlloc> {
    let copy = body.instructions[load as usize];
    let id = append_copy(body, ArgumentFactsSource::SameBody, load, &copy)?;
    let fresh = append_temp(body, copy.r#type, id)?;
    body.instructions[id as usize].result = fresh;
    insert_after(body, site.block, site.after, id);
    let mut i = body.instructions[id as usize].next;
    while i != kNoId {
        for_each_operand_mut(
            &mut body.operands,
            &mut body.instructions[i as usize],
            |v| {
                if v.is(ValueKind::Temp) && v.index == copy.result {
                    *v = Value::temp(fresh);
                }
                Ok::<_, BadAlloc>(())
            },
        )?;
        i = body.instructions[i as usize].next;
    }
    Ok(())
}

pub static LOAD_AGAIN_WHERE_RARE: PassFunction = PassFunction {
    run: load_again_where_rare,
};

pub fn load_again_where_rare(c: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if c.body.layout.len() < 2 {
        return Ok(false);
    }
    c.ensure_cfg()?;
    let mut number_of = Vec::new();
    let mut numbers = find_numbers(c, &mut number_of)?;
    if numbers.is_empty() {
        return Ok(false);
    }
    find_readers(c, &number_of, &mut numbers)?;
    numbers.retain(|number| !number.held && number.reader != kNoId && number.count != 0);
    if numbers.is_empty() {
        return Ok(false);
    }
    let mut forest = LoopForest::default();
    find_loops(&c.body, &c.cfg, &mut forest)?;
    let mut memory = Memory {
        c,
        writes: Vec::new(),
        seen: Vec::new(),
        work: Vec::new(),
    };
    vector::assign(&mut memory.writes, c.body.blocks.len(), None)?;
    let mut kept = Vec::new();
    for number in &numbers {
        let mut again = true;
        for &site in &number.sites[..number.count] {
            let b = site.block as usize;
            let inner = forest.innermost[b];
            again = again
                && c.cfg.flags[b] & (BF_HANDLER | BF_EH) == 0
                && forest.innermost.dropped[b] == 0
                && (inner == kNoId || forest.innermost.contains(inner, number.home))
                && memory.keeps(number, site)?;
        }
        vector::push(&mut kept, again)?;
    }
    let mut changed = false;
    for (number, _) in numbers.iter().zip(kept).filter(|(_, again)| *again) {
        for &site in &number.sites[..number.count] {
            load_again(&mut c.body, number.load, site)?;
        }
        changed = true;
    }
    Ok(changed)
}
