//! Reads the source of a frame object's field instead of its copy, while
//! both hold the same value.

use super::*;
use std::collections::BTreeMap;

/// The registers that a bulk operation out of line writes.
const BULK_CLOBBERS: u32 =
    (1u32 << R10) | (1u32 << R11) | (1u32 << RDI) | (1u32 << RSI) | (1u32 << RCX);
/// Those that a copy in place does.
const DIRECT_CLOBBERS: u32 = (1u32 << R10) | (1u32 << R11);

/// A field that holds a copy: the bytes `lo..hi` of the frame that `object`
/// has there are those at `src`.
#[derive(Clone, Copy)]
struct Copied {
    object: u32,
    lo: i32,
    hi: i32,
    src: Operand,
    /// The frame object that `src` is in, if it is in one.
    src_object: u32,
    /// The registers that `src` names.
    regs: u32,
}

impl Copied {
    fn covers(&self, object: u32, at: i32, past: i64) -> bool {
        self.object == object && self.lo <= at && past <= self.hi as i64
    }

    /// Whether a write to the bytes `lo..hi` of the frame changes the source.
    fn reads(&self, lo: i32, hi: i32) -> bool {
        self.src.disp < hi && lo < self.src.disp.wrapping_add(self.hi - self.lo)
    }
}

/// The copies that hold at one place of a block. No two fields of an object
/// overlap: the write that makes a copy ends those it covers.
#[derive(Default)]
struct Copies {
    /// All of them, while there are few.
    few: Vec<Copied>,
    /// All of them, once there are more than [`Copies::FEW`].
    many: Index,
    indexed: bool,
}

/// Where a copy is filed besides its place: its key and its number.
type Filed = (u32, i32, u32);

/// Many copies, by what ends them. What is filed under a source or a register
/// may have ended by other means: its number then is not the one at its key.
#[derive(Default)]
struct Index {
    by_place: BTreeMap<(u32, i32), (Copied, u32)>,
    by_source: BTreeMap<u32, Vec<Filed>>,
    outside: Vec<Filed>,
    by_register: [Vec<Filed>; 16],
    registers: u32,
    made: u32,
}

/// The registers of a mask.
fn registers(mut mask: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        let register = mask.trailing_zeros() as usize;
        (mask != 0).then(|| {
            mask &= mask - 1;
            register
        })
    })
}

impl Index {
    fn clear(&mut self) {
        self.by_place.clear();
        self.by_source.clear();
        self.outside.clear();
        for register in registers(self.registers) {
            self.by_register[register].clear();
        }
        self.registers = 0;
    }

    fn push(&mut self, copy: Copied) {
        let filed = (copy.object, copy.lo, self.made);
        self.by_place
            .insert((copy.object, copy.lo), (copy, self.made));
        self.made = self.made.wrapping_add(1);
        match copy.src_object {
            kNoId => self.outside.push(filed),
            object => self.by_source.entry(object).or_default().push(filed),
        }
        self.registers |= copy.regs;
        for register in registers(copy.regs) {
            self.by_register[register].push(filed);
        }
    }

    fn find(&self, object: u32, at: i32, past: i64) -> Option<Copied> {
        let (_, (copy, _)) = self.by_place.range(..=(object, at)).next_back()?;
        copy.covers(object, at, past).then_some(*copy)
    }

    /// The copy filed as `filed`, unless it has ended.
    fn current(&self, (object, lo, number): Filed) -> Option<&Copied> {
        let (copy, made) = self.by_place.get(&(object, lo))?;
        (*made == number).then_some(copy)
    }

    fn write(&mut self, object: u32, lo: i32, hi: i32, escapes: bool) {
        if lo < hi {
            // The fields before `hi` that end after `lo` are the last ones.
            while let Some((&key, (copy, _))) = self.by_place.range(..(object, hi)).next_back()
                && copy.object == object
                && lo < copy.hi
            {
                self.by_place.remove(&key);
            }
        }
        if let Some(mut filed) = self.by_source.remove(&object) {
            filed.retain(|&at| match self.current(at) {
                Some(copy) if copy.reads(lo, hi) => {
                    self.by_place.remove(&(at.0, at.1));
                    false
                }
                current => current.is_some(),
            });
            self.by_source.insert(object, filed);
        }
        if escapes {
            let outside = std::mem::take(&mut self.outside);
            self.end(outside);
        }
    }

    fn clobber(&mut self, clobbered: u32) {
        for register in registers(self.registers & clobbered) {
            let filed = std::mem::take(&mut self.by_register[register]);
            self.end(filed);
        }
        self.registers &= !clobbered;
    }

    fn end(&mut self, filed: Vec<Filed>) {
        for at in filed {
            if self.current(at).is_some() {
                self.by_place.remove(&(at.0, at.1));
            }
        }
    }
}

impl Copies {
    /// How many are searched one by one.
    const FEW: usize = 32;

    fn clear(&mut self) {
        self.few.clear();
        if self.indexed {
            self.many.clear();
            self.indexed = false;
        }
    }

    fn push(&mut self, copy: Copied) -> Result<(), BadAlloc> {
        if !self.indexed && self.few.len() < Self::FEW {
            return vector::push(&mut self.few, copy);
        }
        self.indexed = true;
        for copy in self.few.drain(..) {
            self.many.push(copy);
        }
        self.many.push(copy);
        Ok(())
    }

    /// The copy that the bytes from `at` to `past` of `object` are part of.
    fn find(&self, object: u32, at: i32, past: i64) -> Option<Copied> {
        if self.indexed {
            return self.many.find(object, at, past);
        }
        let mut few = self.few.iter();
        few.find(|copy| copy.covers(object, at, past)).copied()
    }

    /// Ends the copies that a write to the bytes `lo..hi` of `object`
    /// changes. Pointers may reach an object that `escapes`.
    fn write(&mut self, object: u32, lo: i32, hi: i32, escapes: bool) {
        if self.indexed {
            return self.many.write(object, lo, hi, escapes);
        }
        self.few.retain(|copy| {
            !((copy.object == object && copy.lo < hi && lo < copy.hi)
                || (copy.src_object == object && copy.reads(lo, hi))
                || (copy.src_object == kNoId && escapes))
        });
    }

    /// Ends the copies whose source names a register of `clobbered`.
    fn clobber(&mut self, clobbered: u32) {
        if self.indexed {
            return self.many.clobber(clobbered);
        }
        self.few.retain(|copy| copy.regs & clobbered == 0);
    }
}

fn registers_of(op: &Operand) -> u32 {
    let mut mask = 0u32;
    if op.reg < 16 {
        mask |= 1u32 << op.reg;
    }
    if op.index != kNoReg && op.index < 16 {
        mask |= 1u32 << op.index;
    }
    mask
}

struct Forwarding<'a> {
    index: FrameObjectIndex<'a>,
    tracked: Vec<u8>,
    wide_bulk: bool,
    avx512f: bool,
    copies: Copies,
    rewritten: u32,
}

impl Forwarding<'_> {
    /// The frame object that `op` names directly.
    fn object_of(&self, op: &Operand) -> u32 {
        if op.kind != OperandKind::Mem
            || op.reg != kFrame
            || op.index != kNoReg
            || op.symbol != kNoId
        {
            return kNoId;
        }
        self.index.find(op.disp)
    }

    fn forward_read(&mut self, inst: &mut Inst, operand: usize) {
        let object = self.object_of(&inst.ops[operand]);
        if object == kNoId || inst.flags & MF_VOLATILE.0 != 0 {
            return;
        }
        let at = inst.ops[operand].disp;
        let past = at as i64 + register_bytes(inst.r#type) as i64;
        let Some(copy) = self.copies.find(object, at, past) else {
            return;
        };
        if i32::try_from(copy.src.disp as i64 + at as i64 - copy.lo as i64).is_ok() {
            inst.ops[operand] = copy.src.displaced(at - copy.lo);
            self.rewritten = self.rewritten.wrapping_add(1);
        }
    }

    fn forward_reads(&mut self, inst: &mut Inst) {
        if inst.nops != 2 {
            return;
        }
        match opcode(inst) {
            Op::Cmp | Op::Test if !inst.ops[1].is_mem() => self.forward_read(inst, 0),
            Op::Load
            | Op::Cmp
            | Op::Test
            | Op::Add
            | Op::Sub
            | Op::And
            | Op::Or
            | Op::Xor
            | Op::Imul
                if plain_gpr(&inst.ops[0]) =>
            {
                self.forward_read(inst, 1);
            }
            _ => {}
        }
    }

    /// Ends the copies that the memory `inst` writes changes.
    fn note_write(&mut self, inst: &Inst, bulk: bool) {
        let writes = inst.nops > 0
            && inst.ops[0].kind == OperandKind::Mem
            && !matches!(opcode(inst), Op::Cmp | Op::Test | Op::Bt);
        if !bulk && !writes {
            return;
        }
        let object = self.object_of(&inst.ops[0]);
        if object == kNoId {
            return self.copies.clear();
        }
        let bytes = match bulk {
            true => inst.aux,
            false => register_bytes(inst.r#type),
        };
        let lo = inst.ops[0].disp;
        let escapes = self.tracked[object as usize] == 0;
        self.copies
            .write(object, lo, lo.wrapping_add(bytes as i32), escapes);
    }

    /// The registers that bulk operation `inst` writes.
    fn bulk_clobbers(&self, inst: &Inst) -> u32 {
        use super::super::super::bulk_policy_h::{always_direct_zero_for, direct_copy_for};
        if opcode(inst) == Op::CopyBytes {
            match direct_copy_for(
                inst.aux as u64,
                inst.aux2 as u64,
                self.wide_bulk,
                self.avx512f,
            ) {
                true => DIRECT_CLOBBERS,
                false => BULK_CLOBBERS,
            }
        } else {
            match always_direct_zero_for(inst.aux as u64, self.wide_bulk, self.avx512f) {
                true => 0,
                false => BULK_CLOBBERS,
            }
        }
    }

    /// Notes that the `bytes` at `to` are now those at `src`.
    fn note_copy(&mut self, to: &Operand, bytes: i32, src: Operand) -> Result<(), BadAlloc> {
        let object = self.object_of(to);
        if object == kNoId {
            return Ok(());
        }
        self.copies.push(Copied {
            object,
            lo: to.disp,
            hi: to.disp.wrapping_add(bytes),
            src,
            src_object: self.object_of(&src),
            regs: registers_of(&src),
        })
    }

    /// Notes a short copy, and a load whose value the next instruction
    /// stores.
    fn note_copies(
        &mut self,
        inst: &Inst,
        previous: Option<&Inst>,
        clobbers: u32,
    ) -> Result<(), BadAlloc> {
        if inst.nops != 2 {
            return Ok(());
        }
        if opcode(inst) == Op::CopyBytes
            && inst.flags & MF_COPY_DYNAMIC.0 == 0
            && (1..=16).contains(&inst.aux)
        {
            let mut source = inst.ops[1];
            if source.kind == OperandKind::Reg && source.reg < 16 {
                source = Operand::make_mem(source.reg, 0, kNoReg, 1);
            }
            if source.kind == OperandKind::Mem
                && source.symbol == kNoId
                && registers_of(&source) & clobbers == 0
            {
                self.note_copy(&inst.ops[0], inst.aux as i32, source)?;
            }
        }
        if opcode(inst) == Op::Store
            && plain_gpr(&inst.ops[1])
            && inst.ops[1].reg == R11
            && let Some(load) = previous
            && opcode(load) == Op::Load
            && load.nops == 2
            && plain_gpr(&load.ops[0])
            && load.ops[0].reg == R11
            && load.r#type == inst.r#type
            && load.ops[1].kind == OperandKind::Mem
            && load.ops[1].symbol == kNoId
            && registers_of(&load.ops[1]) & (1u32 << R11) == 0
        {
            let bytes = register_bytes(inst.r#type) as i32;
            self.note_copy(&inst.ops[0], bytes, load.ops[1])?;
        }
        Ok(())
    }

    fn block(&mut self, insts: &mut [Inst]) -> Result<(), BadAlloc> {
        self.copies.clear();
        for at in 0..insts.len() {
            let (before, rest) = insts.split_at_mut(at);
            let inst = &mut rest[0];
            if matches!(opcode(inst), Op::Nop | Op::Jcc | Op::Jmp) {
                continue;
            }
            self.forward_reads(inst);
            let bulk = matches!(opcode(inst), Op::CopyBytes | Op::ZeroBytes)
                && inst.flags & MF_COPY_DYNAMIC.0 == 0;
            if !simple_inst(inst) && !bulk {
                self.copies.clear();
                continue;
            }
            self.note_write(inst, bulk);
            let clobbers = match bulk {
                true => self.bulk_clobbers(inst),
                false => match written_reg(inst) {
                    written if written != kNoReg && written < 16 => 1u32 << written,
                    _ => 0,
                },
            };
            if clobbers != 0 {
                self.copies.clobber(clobbers);
            }
            self.note_copies(inst, before.last(), clobbers)?;
        }
        Ok(())
    }
}

pub fn forward_frame_copies(f: &mut Function, objects: &Vec<FrameObject>) -> Result<u32, BadAlloc> {
    if objects.is_empty()
        || f.stack_size == 0
        || f.variadic
        || f.eh_records_pushed
        || !f.eh.landings.is_empty()
    {
        return Ok(0);
    }
    let index = crate::compat::cpp_try!(FrameObjectIndex::new(objects));
    let tracked = crate::compat::cpp_try!(tracked_frame_objects(f, &index));
    let mut forwarding = Forwarding {
        index,
        tracked,
        wide_bulk: f.wide_bulk,
        avx512f: f.avx512f,
        copies: Copies::default(),
        rewritten: 0,
    };
    for block in &f.blocks {
        let insts = block.first as usize..(block.first + block.count) as usize;
        forwarding.block(&mut f.insts[insts])?;
    }
    Ok(forwarding.rewritten)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The index knows after each step what a search of all copies finds.
    #[test]
    fn many_copies_end_as_few_do() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut draw = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % below
        };
        let mut few = Copies::default();
        let mut many = Copies {
            indexed: true,
            ..Copies::default()
        };
        for step in 0..40_000 {
            let object = draw(4) as u32;
            let lo = (object as i32) * 256 + draw(24) as i32 * 4;
            let hi = lo + 4 + draw(4) as i32 * 4;
            match draw(12) {
                0 if draw(20) == 0 => {
                    few.clear();
                    many.clear();
                    many.indexed = true;
                }
                0 | 1 => {
                    let clobbered = 1u32 << draw(16);
                    few.clobber(clobbered);
                    many.clobber(clobbered);
                }
                2..=4 => {
                    let escapes = draw(8) == 0;
                    few.write(object, lo, hi, escapes);
                    many.write(object, lo, hi, escapes);
                }
                _ => {
                    few.write(object, lo, hi, false);
                    many.write(object, lo, hi, false);
                    let source = draw(6) as u32;
                    let (src_object, reg) = match source < 4 {
                        true => (source, kFrame),
                        false => (kNoId, draw(16) as Reg),
                    };
                    let disp = (source as i32) * 256 + draw(24) as i32 * 4;
                    let src = Operand::make_mem(reg, disp, kNoReg, 1);
                    let regs = registers_of(&src);
                    let copy = Copied {
                        object,
                        lo,
                        hi,
                        src,
                        src_object,
                        regs,
                    };
                    few.few.push(copy);
                    many.many.push(copy);
                }
            }
            let found = |copies: &Copies| {
                let mut found = Vec::new();
                for object in 0..4u32 {
                    for word in 0..28 {
                        let at = (object as i32) * 256 + word * 4;
                        let copy = copies.find(object, at, at as i64 + 4);
                        found.push(copy.map(|c| (c.lo, c.hi, c.src.reg, c.src.disp)));
                    }
                }
                found
            };
            assert_eq!(found(&few), found(&many), "step {step}");
        }
    }
}
