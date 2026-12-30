use super::function_ir_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h;
use crate::compat::{BadAlloc, vector};

// A loop over an array often computes the next position before the last read
// at the current one. Both are live then, in two registers, and each way back
// to the head of the loop copies one to the other. The later reads can count
// from the next position instead: a field at 4 of an element of 8 bytes is 4
// bytes before it. Then the step can overwrite the register it reads.

/// How far a step may go. An address of Arm64 reaches 256 bytes back.
const kArmStep: i64 = 256;
const kStep: i64 = 4096;
/// How many blocks to look through for the ways from the step to the head.
const kBeyond: usize = 64;

/// A pointer that a loop moves on by a constant.
struct Walk {
    head: BlockId,
    next: TempId,
    step: InstId,
    home: BlockId,
    bytes: i64,
    /// A read after the step that needs the current position itself.
    held: bool,
    /// The blocks between the step and the head, once they were looked for.
    beyond: Option<Vec<BlockId>>,
}

/// The value is that many bytes after the current position of a walk.
#[derive(Clone, Copy)]
struct Place {
    walk: u32,
    offset: i64,
}

/// A read after the step.
#[derive(Clone, Copy)]
struct Read {
    place: Place,
    block: BlockId,
    previous: InstId,
    inst: InstId,
    /// Which operand, or none for an instruction that forms an address.
    operand: Option<u32>,
}

#[derive(Default)]
struct Walks {
    walks: Vec<Walk>,
    places: Vec<Place>,
    reads: Vec<Read>,
}

/// The temp that `v` copies.
fn copied(body: &FunctionBody, mut v: Value) -> Value {
    while v.is(ValueKind::Temp) && v.index >= body.parameter_count {
        let inst = &body.instructions[body.temps[v.index as usize].def as usize];
        if inst.op != Opcode::Copy || !inst.r#type.is_pointer() || !inst.ops[0].is(ValueKind::Temp)
        {
            break;
        }
        v = inst.ops[0];
    }
    v
}

/// How many bytes `inst` adds to its first operand.
fn added(body: &FunctionBody, inst: &Instruction) -> Option<i64> {
    let k = inst.ops[1];
    if inst.op != Opcode::Index || !inst.ops[0].is(ValueKind::Temp) || !k.is(ValueKind::Integer) {
        return None;
    }
    let bytes = i64::try_from(storage_bytes(inst.r#type)).ok()?;
    bytes.checked_mul(body.literals[k.index as usize].low as i64)
}

/// The operand of `inst` that is the address it reads or writes.
fn address_operand(inst: &Instruction) -> Option<u32> {
    match inst.op {
        Opcode::Load => Some(0),
        Opcode::Store => Some(1),
        _ => None,
    }
}

impl Walks {
    fn find(&mut self, c: &FunctionContext<'_>) -> Result<(), BadAlloc> {
        let body = &*c.body;
        let far = match target_model_h::is_aarch64(c.program().target) {
            true => kArmStep,
            false => kStep,
        };
        for &head in &body.layout {
            let mut i = body.blocks[head as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let phi = &body.instructions[i as usize];
                i = phi.next;
                if !phi.r#type.is_pointer() {
                    continue;
                }
                let first = phi.extra_first as usize;
                let edges = &body.operands[first..first + (phi.extra_count & !1) as usize];
                let mut found: Option<Walk> = None;
                let mut one = true;
                for pair in edges.as_chunks::<2>().0 {
                    let next = pair[1];
                    if !next.is(ValueKind::Temp) || next.index < body.parameter_count {
                        continue;
                    }
                    let step = body.temps[next.index as usize].def;
                    let inst = &body.instructions[step as usize];
                    let Some(bytes) = added(body, inst) else {
                        continue;
                    };
                    if bytes == 0
                        || bytes.abs() > far
                        || copied(body, inst.ops[0]) != Value::temp(phi.result)
                    {
                        continue;
                    }
                    one &= found.as_ref().is_none_or(|w| w.next == next.index);
                    found = Some(Walk {
                        head,
                        next: next.index,
                        step,
                        home: kNoId,
                        bytes,
                        held: false,
                        beyond: None,
                    });
                }
                if let Some(walk) = found.filter(|_| one) {
                    if self.places.is_empty() {
                        let none = Place {
                            walk: kNoId,
                            offset: 0,
                        };
                        vector::assign(&mut self.places, body.temps.len(), none)?;
                    }
                    self.places[phi.result as usize].walk = self.walks.len() as u32;
                    vector::push(&mut self.walks, walk)?;
                }
            }
        }
        Ok(())
    }

    fn place(&self, v: Value) -> Option<Place> {
        let known = v.is(ValueKind::Temp) && (v.index as usize) < self.places.len();
        let place = self.places[known.then_some(v.index as usize)?];
        (place.walk != kNoId).then_some(place)
    }

    /// Whether the end of `b`, or an instruction in it if the step of its own
    /// block has been `passed`, comes after the step. None if some ways there
    /// make the step and others do not.
    fn after(
        &mut self,
        c: &FunctionContext<'_>,
        walk: u32,
        b: BlockId,
        passed: bool,
    ) -> Result<Option<bool>, BadAlloc> {
        let walk = &mut self.walks[walk as usize];
        if b == walk.home {
            return Ok(Some(passed));
        }
        if c.cfg.dominates(walk.home, b) {
            return Ok(Some(true));
        }
        if c.cfg.dominates(b, walk.home) {
            return Ok(Some(false));
        }
        if walk.beyond.is_none() {
            let mut beyond = Vec::new();
            let mut at = walk.home;
            let mut next = 0;
            loop {
                for &to in c.cfg.succ.row_slice(at) {
                    if to != walk.head && !beyond.contains(&to) {
                        vector::push(&mut beyond, to)?;
                    }
                }
                if next == beyond.len() || beyond.len() > kBeyond {
                    break;
                }
                at = beyond[next];
                next += 1;
            }
            walk.beyond = Some(beyond);
        }
        let beyond = walk.beyond.as_deref().unwrap_or_default();
        let reached = beyond.len() > kBeyond || beyond.contains(&b);
        Ok((!reached).then_some(false))
    }

    fn read_at(
        &mut self,
        c: &FunctionContext<'_>,
        (block, previous, inst): (BlockId, InstId, InstId),
        passed: &[u32],
    ) -> Result<(), BadAlloc> {
        let body = &*c.body;
        let at = &body.instructions[inst as usize];
        let mut k = 0;
        for_each_operand_const(body, at, |v| {
            let operand = k;
            k += 1;
            let Some(mut place) = self.place(*v) else {
                return Ok(());
            };
            let walk = place.walk;
            if self.walks[walk as usize].step == inst {
                return Ok(());
            }
            let after = self.after(c, walk, block, passed.contains(&walk))?;
            let forms = if at.op == Opcode::Copy && at.r#type.is_pointer() {
                Some(0)
            } else if operand == 0 {
                added(body, at)
            } else {
                None
            };
            let mut read = Read {
                place,
                block,
                previous,
                inst,
                operand: Some(operand),
            };
            if let Some(offset) = forms {
                place.offset = place.offset.wrapping_add(offset);
                if after == Some(true) && at.op == Opcode::Index {
                    read.place = place;
                    read.operand = None;
                    vector::push(&mut self.reads, read)?;
                } else {
                    self.places[at.result as usize] = place;
                }
            } else if after == Some(true)
                && (address_operand(at) == Some(operand)
                    || at.op == Opcode::Call && place.offset == 0)
            {
                vector::push(&mut self.reads, read)?;
            } else if place.offset == 0 {
                self.walks[walk as usize].held |= after != Some(false);
            }
            Ok::<_, BadAlloc>(())
        })
    }

    fn find_reads(&mut self, c: &FunctionContext<'_>) -> Result<(), BadAlloc> {
        let body = &*c.body;
        let mut passed = Vec::new();
        for &b in &c.cfg.rpo {
            let (mut i, mut previous) = (body.blocks[b as usize].first, kNoId);
            passed.clear();
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op != Opcode::Phi {
                    self.read_at(c, (b, previous, i), &passed)?;
                    if inst.op == Opcode::Index
                        && let Some(k) = self.walks.iter().position(|w| w.step == i)
                    {
                        vector::push(&mut passed, k as u32)?;
                    }
                }
                previous = i;
                i = inst.next;
            }
        }
        // What a phi reads, it reads at the end of the block before it.
        for &b in &c.cfg.rpo {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let phi = &body.instructions[i as usize];
                let first = phi.extra_first as usize;
                let edges = &body.operands[first..first + (phi.extra_count & !1) as usize];
                for pair in edges.as_chunks::<2>().0 {
                    if let Some(place) = self.place(pair[1])
                        && place.offset == 0
                        && self.after(c, place.walk, pair[0].index, true)? != Some(false)
                    {
                        self.walks[place.walk as usize].held = true;
                    }
                }
                i = phi.next;
            }
        }
        Ok(())
    }
}

fn count_from_next(body: &mut FunctionBody, read: &Read, walk: &Walk) -> Result<(), BadAlloc> {
    let offset = read.place.offset.wrapping_sub(walk.bytes);
    let mut address = Value::temp(walk.next);
    if read.operand.is_none() || offset != 0 {
        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::U8));
        index.ops[0] = address;
        index.ops[1] = integer_value(body, integer_literal(offset))?;
        let at = &mut body.instructions[read.inst as usize];
        index.location = at.location;
        if read.operand.is_none() {
            (index.result, index.next) = (at.result, at.next);
            *at = index;
            return Ok(());
        }
        let id = append_instruction(body, index)?;
        let pointer = body.pointer_type();
        let fresh = append_temp(body, pointer, id)?;
        body.instructions[id as usize].result = fresh;
        insert_after(body, read.block, read.previous, id);
        address = Value::temp(fresh);
    }
    let at = &mut body.instructions[read.inst as usize];
    match read.operand {
        Some(k @ 0..=2) => at.ops[k as usize] = address,
        Some(k) => body.operands[(at.extra_first + k - 3) as usize] = address,
        None => {}
    }
    Ok(())
}

pub static COUNT_FROM_NEXT_POSITION: PassFunction = PassFunction {
    run: count_from_next_position,
};

pub fn count_from_next_position(c: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut found = Walks::default();
    found.find(c)?;
    if found.walks.is_empty() {
        return Ok(false);
    }
    c.ensure_cfg()?;
    for &b in &c.cfg.rpo {
        let mut i = c.body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &c.body.instructions[i as usize];
            if inst.op == Opcode::Index {
                for walk in found.walks.iter_mut().filter(|w| w.step == i) {
                    walk.home = b;
                }
            }
            i = inst.next;
        }
    }
    if found.walks.iter().any(|w| w.home == kNoId) {
        // A step in a block that nothing reaches.
        return Ok(false);
    }
    found.find_reads(c)?;
    let mut changed = false;
    for read in &found.reads {
        let walk = &found.walks[read.place.walk as usize];
        if !walk.held {
            count_from_next(&mut c.body, read, walk)?;
            changed = true;
        }
    }
    Ok(changed)
}
