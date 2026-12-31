//! What is added to an address, which a load or store can add itself.
use super::*;

/// An access at a constant distance from a register.
#[derive(Clone, Copy)]
struct Reach {
    /// The bytes of one register.
    bytes: i64,
    pair: bool,
    offset: i64,
}

fn signed(field: u32, bits: u32) -> i64 {
    let top = 1i64 << (bits - 1);
    (i64::from(field & ((1 << bits) - 1)) ^ top) - top
}

fn reach(ins: &Instruction) -> Option<Reach> {
    let op = ins.op.0;
    let vector = op >> 26 & 1 != 0;
    // Pairs without a change of the base.
    if op & 0x3b80_0000 == 0x2900_0000 {
        let bytes = match (vector, op >> 30) {
            (false, 0) => 4,
            (false, 2) => 8,
            (true, size @ 0..=2) => 4 << size,
            _ => return None,
        };
        return Some(Reach {
            bytes,
            pair: true,
            offset: signed(ins.field >> 15, 7) * bytes,
        });
    }
    let bytes = if vector && op >> 23 & 1 != 0 {
        16
    } else {
        1 << (op >> 30)
    };
    let offset = if op & 0x3b00_0000 == 0x3900_0000 {
        i64::from(ins.field >> 10 & 4095) * bytes
    } else if op & 0x3b20_0000 == 0x3800_0000 && (op | ins.field) >> 10 & 3 == 0 {
        signed(ins.field >> 12, 9)
    } else {
        return None;
    };
    Some(Reach {
        bytes,
        pair: false,
        offset,
    })
}

/// `ins` with another base and offset, if there is such an instruction.
fn reaching(ins: &Instruction, reach: Reach, base: u32, offset: i64) -> Option<Instruction> {
    let mut moved = *ins;
    moved.rn = base;
    let units = offset / reach.bytes;
    let whole = offset % reach.bytes == 0;
    if reach.pair {
        if !whole || !(-64..64).contains(&units) {
            return None;
        }
        moved.field = ins.field & !(127 << 15) | (units as u32 & 127) << 15;
    } else if whole && (0..4096).contains(&units) {
        moved.op = Op(ins.op.0 | 1 << 24);
        moved.field = (units as u32) << 10;
    } else if (-256..256).contains(&offset) {
        moved.op = Op(ins.op.0 & !(1 << 24));
        moved.field = (offset as u32 & 511) << 12;
    } else {
        return None;
    }
    (touch(&moved).kind == Kind::Memory).then_some(moved)
}

impl Cleanup<'_> {
    /// Adds a constant to the offset of a load or store in place of its base.
    pub(super) fn join_address(&mut self, pc: usize, ins: &Instruction) -> bool {
        let Some(at) = reach(ins) else {
            return false;
        };
        let Some((from, set)) = self.setter(ins.rn) else {
            return false;
        };
        // A store may also write the sum.
        let mut data = *ins;
        data.rn = 31;
        if touch(&data).reads.general >> ins.rn & 1 != 0 {
            return false;
        }
        let reached =
            (self.added(from, &set)).is_some_and(|by| self.reach_by(pc, at, from, &set, by));
        reached || self.reach_from_two(pc, at, (from, &set))
    }

    /// Adds the constant `added` of the instruction `set`, at `from`.
    fn reach_by(&mut self, pc: usize, at: Reach, from: u32, set: &Instruction, added: i64) -> bool {
        let ins = &self.f.code[pc].clone();
        // What replaces its own register can go only with the sum.
        let alone = self.feeder(ins.rn, pc) == Some(from);
        let kept = match set.rn {
            31 => self.general(31).set_until <= from,
            base => self.holds(base, from),
        };
        if !kept && !(alone && set.rn == ins.rn) || set.rn == ins.rn && !alone {
            return false;
        }
        let Some(moved) = reaching(ins, at, set.rn, at.offset + added) else {
            return false;
        };
        if alone {
            self.remove(from);
        }
        self.replace(pc, moved);
        true
    }

    /// Adds two registers, the second one times the size of what is loaded or
    /// stored if the sum does that.
    fn reach_from_two(&mut self, pc: usize, at: Reach, (from, set): (u32, &Instruction)) -> bool {
        let ins = self.f.code[pc];
        let scaled = at.bytes.trailing_zeros() << 10;
        if at.pair
            || at.offset != 0
            || set.op != Op::Add
            || set.fixup != Fixup::None
            || !(set.field == 0 || set.field == scaled)
            || set.rn == 31
            || set.rm == 31
            || self.feeder(ins.rn, pc) != Some(from)
            || !self.holds_without(set.rn, from)
            || !self.holds_without(set.rm, from)
        {
            return false;
        }
        let mut moved = ins;
        moved.op = Op(ins.op.0 & !(1 << 24) | 0x20_0800);
        (moved.rn, moved.rm) = (set.rn, set.rm);
        moved.field = 3 << 13 | u32::from(set.field != 0) << 12;
        if touch(&moved).kind != Kind::Memory {
            return false;
        }
        self.remove(from);
        self.replace(pc, moved);
        true
    }

    /// The constant that `set`, at `from`, adds to its first operand.
    fn added(&self, from: u32, set: &Instruction) -> Option<i64> {
        if set.fixup != Fixup::None {
            return None;
        }
        let immediate = || {
            let units = i64::from(set.field >> 10 & 4095);
            units << (12 * (set.field >> 22 & 1))
        };
        match set.op {
            Op::AddI => Some(immediate()),
            Op::SubI => Some(-immediate()),
            Op::Add if set.field == 0 && set.rm != 31 && set.rn != 31 && set.rm != set.rn => {
                let (at, constant) = self.setter(set.rm)?;
                let is = at < from && constant.op == Op::MovZ && constant.fixup == Fixup::None;
                let shift = 16 * (constant.field >> 21 & 3);
                (is && shift < 32).then(|| i64::from(constant.field >> 5 & 0xffff) << shift)
            }
            _ => None,
        }
    }
}
