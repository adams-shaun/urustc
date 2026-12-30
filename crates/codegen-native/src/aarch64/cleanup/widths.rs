//! How many of the low bits of each register can be set.
use super::joins::{computes, condition_set, field_taken, has_words, mask_of};
use super::numbers::immediate_of;
use super::*;

/// The number of low bits by general register, 64 where nothing is known: of
/// what is in it, and of the first operand that this was made from.
#[derive(Clone, Copy)]
pub(super) struct Widths([u8; 31], [u8; 31]);

/// What is known where each block starts, from the jumps to it.
#[derive(Default)]
pub(super) struct Arrivals {
    /// The number of a block by its first instruction: 0 for none, 1 if
    /// something comes from behind or from a call that unwinds.
    numbers: Vec<u32>,
    known: Vec<Widths>,
}

impl Arrivals {
    pub(super) fn expect(&mut self, starts: &[bool], again: &[bool]) -> Result<(), BadAlloc> {
        vector::resize(&mut self.numbers, again.len(), 0)?;
        let mut count = 1;
        for (at, number) in self.numbers.iter_mut().enumerate() {
            if starts[at] {
                count += u32::from(!again[at]);
                *number = if again[at] { 1 } else { count };
            }
        }
        // (No jump yet.)
        vector::resize(
            &mut self.known,
            count as usize - 1,
            Widths([0; 31], [0; 31]),
        )
    }

    /// A jump with `op` goes to `to`.
    pub(super) fn arrive(&mut self, to: usize, mut widths: Widths, op: Op) {
        if let Some(known) =
            (self.numbers[to].checked_sub(2)).and_then(|number| self.known.get_mut(number as usize))
        {
            if op == Op::Adr {
                // The code between this and the jump writes them.
                widths.forget(16);
                widths.forget(17);
            }
            known.widen(&widths);
        }
    }

    /// What is known at `pc`, where also what precedes can lead.
    pub(super) fn at(&self, pc: usize, falling: Option<Widths>) -> Widths {
        let Some(mut widths) = (self.numbers[pc].checked_sub(2))
            .and_then(|number| self.known.get(number as usize).copied())
        else {
            return Widths::UNKNOWN;
        };
        if let Some(falling) = falling {
            widths.widen(&falling);
        }
        widths
    }
}

impl Widths {
    pub(super) const UNKNOWN: Self = Self([64; 31], [64; 31]);

    /// Keeps what holds for both.
    fn widen(&mut self, other: &Self) {
        for (mine, others) in [(&mut self.0, &other.0), (&mut self.1, &other.1)] {
            for (width, other) in mine.iter_mut().zip(others) {
                *width = (*width).max(*other);
            }
        }
    }

    pub(super) fn of(&self, reg: u32) -> u32 {
        self.0.get(reg as usize).map_or(0, |&width| width.into())
    }

    /// The width of what the instruction that set `reg` had as its first operand.
    pub(super) fn taken_from(&self, reg: u32) -> u32 {
        self.1.get(reg as usize).map_or(64, |&width| width.into())
    }

    /// `to` takes the value of `from`, which holds an earlier one again.
    pub(super) fn rename(&mut self, from: u32, to: u32) {
        self.0[to as usize] = self.0[from as usize];
        self.1[to as usize] = self.1[from as usize];
        self.0[from as usize] = 64;
        self.1[from as usize] = 64;
    }

    /// `reg` holds an earlier value again.
    pub(super) fn forget(&mut self, reg: u32) {
        if let Some(width) = self.0.get_mut(reg as usize) {
            *width = 64;
            self.1[reg as usize] = 64;
        }
    }

    /// Passes `ins`, which touches what `touch` says.
    pub(super) fn pass(&mut self, ins: &Instruction, touch: Touch) {
        // (What an instruction that is not known does to the others is not
        // known either. A call keeps those that a callee has to keep.)
        let writes = match touch.kind {
            Kind::Opaque => touch.writes.general | CLOBBERED | PASSED | TEMPORARIES | (1 << 18),
            _ => touch.writes.general,
        };
        let known = (writes.is_power_of_two() && touch.kind != Kind::Opaque)
            .then(|| self.result(ins))
            .filter(|_| ins.rd < 31 && writes == 1 << ins.rd);
        let taken = self.of(ins.rn);
        let mut rest = writes & !(1 << SP);
        while rest != 0 {
            self.0[rest.trailing_zeros() as usize] = 64;
            self.1[rest.trailing_zeros() as usize] = 64;
            rest &= rest - 1;
        }
        if let Some(width) = known {
            self.0[ins.rd as usize] = width as u8;
            if computes(ins.op) {
                self.1[ins.rd as usize] = taken as u8;
            }
        } else if ins.op == Op::LdpW {
            for reg in [ins.rd, reg_of(ins, Field::Ra)] {
                if let Some(width) = self.0.get_mut(reg as usize) {
                    *width = 32;
                }
            }
        }
    }

    /// The width of what `ins` writes to its first register.
    fn result(&self, ins: &Instruction) -> u32 {
        let most = if has_words(ins) && ins.op != Op::Adr {
            32
        } else {
            64
        };
        let either = || self.of(ins.rn).max(self.of(ins.rm));
        let width = match ins.op {
            Op::LdrB | Op::LdrBReg | Op::LdurB => 8,
            Op::LdrH | Op::LdrHReg | Op::LdurH => 16,
            Op::LdrW | Op::LdrWReg | Op::LdurW => 32,
            Op::MovZ if ins.fixup == Fixup::None => {
                64 - (u64::from(ins.field >> 5 & 0xffff) << (16 * (ins.field >> 21 & 3)))
                    .leading_zeros()
            }
            Op::Csinc | Op::CsincW if condition_set(ins).is_some() => 1,
            Op::Csel | Op::CselW => either(),
            Op::Orr | Op::OrrW | Op::Eor | Op::EorW if ins.field == 0 => either(),
            Op::OrrImm | Op::OrrImmW | Op::EorImm | Op::EorImmW => immediate_of(ins)
                .map_or(most, |bits| self.of(ins.rn).max(64 - bits.leading_zeros())),
            Op::And | Op::AndW | Op::Ands | Op::AndsW if ins.field == 0 => {
                self.of(ins.rn).min(self.of(ins.rm))
            }
            Op::Bic | Op::BicW | Op::Bics | Op::BicsW => self.of(ins.rn),
            Op::Ubfm | Op::UbfmW => match field_taken(ins) {
                Some((low, width)) => self.of(ins.rn).saturating_sub(low).min(width),
                None => most,
            },
            _ => match mask_of(ins) {
                Some(mask) => self.of(ins.rn).min(64 - mask.leading_zeros()),
                None => most,
            },
        };
        width.min(most)
    }
}
