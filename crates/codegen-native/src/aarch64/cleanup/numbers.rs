//! Comparisons and copies that a fact about the numbers in the registers makes shorter.
use super::joins::plain;
use super::*;

const LOW_WORD: u64 = 0xffff_ffff;
const EACH_BYTE: u64 = 0x0101_0101_0101_0101;

/// The conditions `eq`, `ne`, `hs`, `lo`, `hi` and `ls`.
const UNSIGNED: u32 = 0x030f;

impl Cleanup<'_> {
    /// Whether what reads the flags after `pc` looks at one of these
    /// `conditions` in this block.
    pub(super) fn conditions_in(&self, pc: usize, conditions: u32) -> bool {
        for at in pc + 1..(pc + 5).min(self.f.code.len()) {
            let ins = &self.f.code[at];
            if self.starts[at] || self.touches[at].kind == Kind::Opaque {
                return !self.before[at].flags;
            }
            if self.touches[at].reads.flags {
                let condition = match ins.op {
                    Op::BCond => ins.rd,
                    Op::Csel | Op::CselW | Op::Csinc | Op::CsincW | Op::Fcsel => {
                        ins.field >> 12 & 15
                    }
                    _ => return false,
                };
                if conditions >> condition & 1 == 0
                    || self.touches[at].kind == Kind::Branch
                        && self.target(ins).is_none_or(|to| self.before[to].flags)
                {
                    return false;
                }
            }
            if self.touches[at].writes.flags || !self.after(at).flags {
                return true;
            }
        }
        false
    }

    /// The number that the instruction which set `reg` makes on its own.
    fn constant(&self, reg: u32) -> Option<u64> {
        let (_, set) = self.setter(reg)?;
        if set.fixup != Fixup::None {
            return None;
        }
        let part = u64::from(set.field >> 5 & 0xffff) << (16 * (set.field >> 21 & 3));
        match set.op {
            Op::MovZ => Some(part),
            Op::MovN => Some(!part),
            Op::MovNW => Some(!part & LOW_WORD),
            Op::OrrImm | Op::OrrImmW if set.rn == 31 => immediate_of(&set),
            _ => None,
        }
    }

    /// A comparison of a number of at most 32 bits with the largest one needs
    /// no register for that: `cmn` adds one.
    pub(super) fn join_largest(&mut self, pc: usize, ins: &Instruction) -> bool {
        if ins.rd != 31
            || ins.field != 0
            || self.width(ins.rn) > 32
            || self.constant(ins.rm) != Some(LOW_WORD)
            || !self.conditions_in(pc, UNSIGNED)
        {
            return false;
        }
        self.replace(pc, plain(Op::AddsIW, 31, ins.rn, 0, 1 << 10));
        true
    }

    /// `(byte - low) as u8 <= most` needs no cut to a byte. A byte below `low`
    /// gives a number near the top of 32 bits. That is above `most` as well if
    /// the cut one is.
    pub(super) fn join_byte_range(&mut self, pc: usize, cut: &Instruction) -> bool {
        let Some((_, difference)) = self.setter(cut.rn) else {
            return false;
        };
        let Some(compare) = self.f.code.get(pc + 1).copied() else {
            return false;
        };
        let twelve =
            |ins: &Instruction| (ins.field >> 22 & 1 == 0).then_some(ins.field >> 10 & 0xfff);
        let (Some(low), Some(most)) = (twelve(&difference), twelve(&compare)) else {
            return false;
        };
        if difference.op != Op::SubIW
            || difference.fixup != Fixup::None
            || self.widths.taken_from(cut.rn) > 8
            || self.starts[pc + 1]
            || compare.op != Op::SubsIW
            || compare.fixup != Fixup::None
            || compare.rd != 31
            || compare.rn != cut.rd
            || low + most >= 256
            || self.after(pc + 1).general >> cut.rd & 1 != 0
            || !self.conditions_in(pc + 1, UNSIGNED)
        {
            return false;
        }
        self.gone[pc] = true;
        self.replace(pc + 1, plain(Op::SubsIW, 31, cut.rn, 0, compare.field));
        true
    }

    /// One byte in every place, for the vector registers.
    pub(super) fn join_splat(&mut self, pc: usize, ins: &Instruction) -> bool {
        let Some((from, product)) = self.computed_for(ins.rn, pc) else {
            return false;
        };
        if product.op != Op::Mul {
            return false;
        }
        for (byte, places) in [(product.rn, product.rm), (product.rm, product.rn)] {
            let narrow = if byte == product.rd {
                self.widths.taken_from(byte)
            } else {
                self.width(byte)
            };
            if narrow <= 8
                && self.holds_without(byte, from)
                && self.holds(places, from)
                && self.constant(places) == Some(EACH_BYTE)
            {
                self.remove(from);
                self.replace(pc, plain(Op::VDupXB, ins.rd, byte, 0, 0));
                return true;
            }
        }
        false
    }
}

/// The number in a logical immediate.
pub(super) fn immediate_of(ins: &Instruction) -> Option<u64> {
    let and = match ins.op {
        Op::OrrImm | Op::EorImm => Op::AndImm,
        Op::OrrImmW | Op::EorImmW => Op::AndImmW,
        _ => return None,
    };
    joins::mask_of(&Instruction { op: and, ..*ins })
}
