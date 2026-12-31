//! Comparisons and copies that a fact about the numbers in the registers makes shorter.
use super::joins::{condition_set, plain};
use super::*;

pub(super) const LOW_WORD: u64 = 0xffff_ffff;
const EACH_BYTE: u64 = 0x0101_0101_0101_0101;

/// The conditions `eq`, `ne`, `hs`, `lo`, `hi` and `ls`.
const UNSIGNED: u32 = 0x030f;
/// The conditions `eq` and `ne`.
const EQUALITY: u32 = 3;

/// How far behind a cut its comparison is looked for.
const REACH: usize = 8;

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
                    Op::Ccmp | Op::CcmpW | Op::CcmpI | Op::CcmpIW => ins.field >> 12 & 15,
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

    /// The outcome of a comparison that became a number to be compared with zero.
    /// If the flags are still there, what follows can read them.
    pub(super) fn join_outcome(&mut self, pc: usize, test: &Instruction) -> bool {
        let Some((from, condition)) =
            (self.setter(test.rn)).and_then(|(from, set)| Some((from, condition_set(&set)?)))
        else {
            return false;
        };
        if self.flags.set_until > from || !self.conditions_in(pc, EQUALITY) {
            return false;
        }
        self.gone[pc] = true;
        for at in pc + 1..self.f.code.len() {
            if self.starts[at] || self.touches[at].kind == Kind::Opaque {
                break;
            }
            if self.touches[at].reads.flags {
                let mut reader = self.f.code[at];
                if reader.op == Op::BCond {
                    reader.rd = condition ^ (reader.rd & 1) ^ 1;
                } else {
                    let asked = condition ^ (reader.field >> 12 & 1) ^ 1;
                    reader.field = reader.field & !(15 << 12) | asked << 12;
                }
                self.replace(at, reader);
            }
            if self.touches[at].writes.flags || !self.after(at).flags {
                break;
            }
        }
        true
    }

    /// The number that the instruction which set `reg` makes on its own.
    fn constant(&self, reg: u32) -> Option<u64> {
        let (_, set) = self.setter(reg)?;
        number_of(&set)
    }

    /// Keeps in mind which number the instruction at `pc` leaves where.
    pub(super) fn keep_number(&mut self, pc: usize) {
        let ins = &self.f.code[pc];
        let made = match self.numbers.get(ins.rd as usize) {
            Some(&Some(old)) if ins.op == Op::MovK => with_part(old, ins),
            _ => number_of(ins),
        };
        let mut set = self.touches[pc].writes.general;
        while set != 0 {
            self.numbers[set.trailing_zeros() as usize] = made;
            set &= set - 1;
        }
    }

    /// The number that `reg` holds, if this block has put it there.
    pub(super) fn held_number(&self, reg: u32) -> Option<u64> {
        let (_, set) = self.setter(reg)?;
        self.numbers[reg as usize].filter(|_| set.op == Op::MovK || number_of(&set).is_some())
    }

    /// A number that is in the register already need not be made again.
    pub(super) fn join_number(&mut self, pc: usize, ins: &Instruction) -> bool {
        let Some(mut number) = number_of(ins).filter(|_| ins.rd != 31) else {
            return false;
        };
        let mut ends = pc + 1;
        while let Some(part) = self.f.code.get(ends)
            && part.op == Op::MovK
            && part.rd == ins.rd
            && !self.starts[ends]
            && let Some(more) = with_part(number, part)
        {
            number = more;
            ends += 1;
        }
        if self.held_number(ins.rd) != Some(number) {
            return false;
        }
        self.gone[pc..ends].fill(true);
        true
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
        let twelve =
            |ins: &Instruction| (ins.field >> 22 & 1 == 0).then_some(ins.field >> 10 & 0xfff);
        let Some(low) = twelve(&difference) else {
            return false;
        };
        if difference.op != Op::SubIW
            || difference.fixup != Fixup::None
            || self.widths.taken_from(cut.rn) > 8
            || cut.rd == 31
        {
            return false;
        }
        // Other tests of a chain can stand between the cut and its comparison.
        for at in pc + 1..(pc + 1 + REACH).min(self.f.code.len()) {
            let compare = self.f.code[at];
            let touch = self.touches[at];
            if self.starts[at] || touch.kind == Kind::Opaque || touch.kind == Kind::Branch {
                return false;
            }
            if touch.reads.general >> cut.rd & 1 == 0 {
                if (touch.writes.general >> cut.rd | touch.writes.general >> cut.rn) & 1 != 0 {
                    return false;
                }
                continue;
            }
            let most = match compare.op {
                Op::SubsIW if compare.rd == 31 => twelve(&compare),
                Op::CcmpIW => Some(compare.rm),
                _ => None,
            };
            if compare.fixup != Fixup::None
                || compare.rn != cut.rd
                || most.is_none_or(|most| low + most >= 256)
                || self.after(at).general >> cut.rd & 1 != 0
                || !self.conditions_in(at, UNSIGNED)
            {
                return false;
            }
            self.gone[pc] = true;
            self.replace(
                at,
                Instruction {
                    rn: cut.rn,
                    ..compare
                },
            );
            return true;
        }
        false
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

/// The number that `ins` makes on its own.
fn number_of(ins: &Instruction) -> Option<u64> {
    if ins.fixup != Fixup::None {
        return None;
    }
    let part = u64::from(ins.field >> 5 & 0xffff) << (16 * (ins.field >> 21 & 3));
    match ins.op {
        Op::MovZ => Some(part),
        Op::MovN => Some(!part),
        Op::MovNW => Some(!part & LOW_WORD),
        Op::OrrImm | Op::OrrImmW if ins.rn == 31 => immediate_of(ins),
        _ => None,
    }
}

/// `number` with the 16 bits that the `movk` puts into it.
fn with_part(number: u64, ins: &Instruction) -> Option<u64> {
    let shift = 16 * (ins.field >> 21 & 3);
    let part = u64::from(ins.field >> 5 & 0xffff);
    (ins.fixup == Fixup::None).then_some(number & !(0xffff << shift) | part << shift)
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
