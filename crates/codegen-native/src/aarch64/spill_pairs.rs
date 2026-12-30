//! Puts spilled values that the code stores or loads one after the other next
//! to each other in the frame, where one instruction can take both.
//!
//! The allocator hands out spill slots in the order in which the values begin.
//! Which of them the code saves around the same call or loads for the same
//! block shows only in the finished code. The slots are all alike and nothing
//! else knows their places, so here they change places among themselves.
use super::aarch64_mir_h::{Fixup, Function, Instruction, Op};
use super::lowir_instruction_h::kNoId;
use crate::compat::{BadAlloc, vector};

/// How many instructions may lie between two accesses that become one.
const REACH: u32 = 8;

/// Slots are eight bytes. This is how many of them loads and stores of every
/// width reach.
const REACHED: usize = 512;

/// Two slots that an instruction could take together, and how often.
#[derive(Clone, Copy)]
struct Neighbours {
    slots: (u16, u16),
    weight: u64,
}

/// The width of what a load or store with a scaled offset moves, as a shift.
fn scale(op: Op) -> Option<u32> {
    Some(match op {
        Op::LdrB | Op::LdrSBW | Op::LdrSBX | Op::StrB => 0,
        Op::LdrH | Op::LdrSHW | Op::LdrSHX | Op::StrH => 1,
        Op::LdrW | Op::LdrSW | Op::StrW | Op::LdrS | Op::StrS => 2,
        Op::LdrX | Op::StrX | Op::LdrD | Op::StrD => 3,
        _ => return None,
    })
}

struct Pairing<'a> {
    f: &'a mut Function,
    first: usize,
    base: u32,
    /// Which slots of the frame can move.
    free: [bool; REACHED],
}

impl Pairing<'_> {
    /// The slot that `ins` loads or stores, and where in it.
    fn access(&self, ins: &Instruction) -> Option<(usize, u32)> {
        if ins.rn != self.base || ins.fixup != Fixup::None {
            return None;
        }
        let offset = (ins.field >> 10 & 4095) << scale(ins.op)?;
        Some(((offset / 8) as usize, offset % 8))
    }

    /// Keeps in place what the code reaches in another way. Nothing moves if
    /// that is not clear.
    fn keep_reached(&mut self) -> bool {
        for ins in &self.f.code[self.first..] {
            if ins.rn != self.base || self.access(ins).is_some() {
                continue;
            }
            let word = ins.op.0 | ins.field;
            let (from, bytes) = match ins.op {
                Op::AddI if ins.rd == 31 => continue, // The frame ends here.
                Op::AddI => ((word >> 10 & 4095) << ((word >> 22 & 1) * 12), 8),
                Op::LdrQ | Op::StrQ => ((word >> 10 & 4095) * 16, 16),
                Op::LdpX | Op::StpX | Op::LdpD | Op::StpD => ((word >> 15 & 63) * 8, 16),
                Op::LdpW | Op::StpW | Op::LdpS | Op::StpS => ((word >> 15 & 63) * 4, 8),
                Op::LdpQ | Op::StpQ => ((word >> 15 & 63) * 16, 32),
                Op::LdpXPost => continue,
                Op::LdurX if word >> 10 & 3 == 1 => continue, // This one moves the pointer, too.
                op if op.0 & 0x0a00_0000 != 0x0800_0000 && self.base == 31 => {
                    // Register 31 is zero for most of these.
                    if matches!(op, Op::Add | Op::Sub) && ins.field >> 21 & 1 != 0 {
                        return false;
                    }
                    continue;
                }
                _ => return false,
            };
            let last = (from + bytes - 1) / 8;
            for slot in from / 8..=last {
                if let Some(free) = self.free.get_mut(slot as usize) {
                    *free = false;
                }
            }
        }
        true
    }

    /// Which slots follow each other, the most frequent ones first.
    fn neighbours(&self, frequency: &[u64]) -> Result<Vec<Neighbours>, BadAlloc> {
        let mut starts = Vec::new();
        for (block, &label) in self.f.labels.iter().enumerate() {
            if label != kNoId {
                let weight = frequency.get(block).copied().unwrap_or(1).max(1);
                vector::push(&mut starts, (label as usize, weight))?;
            }
        }
        starts.sort_unstable();
        let mut starts = starts.into_iter().peekable();
        let mut weight = 1;
        // The last load and the last store of a slot.
        let mut last = [None::<(usize, usize)>; 2];
        let mut found = Vec::new();
        for (pc, ins) in self.f.code.iter().enumerate() {
            while let Some((_, begins)) = starts.next_if(|&(start, _)| start <= pc) {
                weight = begins;
                last = [None; 2];
            }
            if pc < self.first || !matches!(ins.op, Op::LdrX | Op::StrX) {
                continue;
            }
            let Some((slot, _)) = self.access(ins) else {
                continue;
            };
            let same = &mut last[usize::from(ins.op == Op::StrX)];
            if !self.free.get(slot).is_some_and(|&free| free) {
                continue;
            }
            if let Some((other, at)) = *same
                && other != slot
                && pc - at <= REACH as usize
            {
                let slots = (other.min(slot) as u16, other.max(slot) as u16);
                vector::push(&mut found, Neighbours { slots, weight })?;
                // Each access is part of one pair at most.
                *same = None;
                continue;
            }
            *same = Some((slot, pc));
        }
        found.sort_unstable_by_key(|neighbours| neighbours.slots);
        found.dedup_by(|next, kept| {
            let same = next.slots == kept.slots;
            if same {
                kept.weight = kept.weight.saturating_add(next.weight);
            }
            same
        });
        found.sort_by_key(|neighbours| std::cmp::Reverse(neighbours.weight));
        Ok(found)
    }

    fn run(&mut self, frequency: &[u64]) -> Result<(), BadAlloc> {
        if !self.keep_reached() {
            return Ok(());
        }
        let found = self.neighbours(frequency)?;
        if found.is_empty() {
            return Ok(());
        }
        let mut moved = [u16::MAX; REACHED];
        let mut taken = [false; REACHED];
        let mut even = (0..REACHED / 2)
            .map(|pair| 2 * pair)
            .filter(|&slot| self.free[slot] && self.free[slot + 1]);
        for Neighbours { slots, .. } in &found {
            let (a, b) = (slots.0 as usize, slots.1 as usize);
            if moved[a] != u16::MAX || moved[b] != u16::MAX {
                continue;
            }
            let Some(place) = even.next() else {
                break;
            };
            moved[a] = place as u16;
            moved[b] = place as u16 + 1;
            taken[place] = true;
            taken[place + 1] = true;
        }
        let mut rest = (0..REACHED).filter(|&slot| self.free[slot] && !taken[slot]);
        for slot in 0..REACHED {
            if self.free[slot] && moved[slot] == u16::MAX {
                moved[slot] = rest.next().unwrap_or(slot) as u16;
            }
        }
        for pc in self.first..self.f.code.len() {
            let ins = self.f.code[pc];
            if let Some((slot, within)) = self.access(&ins)
                && let Some(&to) = moved.get(slot)
                && to != u16::MAX
                && let Some(shift) = scale(ins.op)
            {
                self.f.code[pc].field = (u32::from(to) * 8 + within) >> shift << 10;
            }
        }
        Ok(())
    }
}

/// `homes` tells which slots at `base` hold spilled values. `first` is where
/// the prologue ends, and `frequency` how often each block runs.
pub fn pair_spills(
    f: &mut Function,
    first: u32,
    base: u32,
    homes: &[u8],
    frequency: &[u64],
) -> Result<(), BadAlloc> {
    let mut free = [false; REACHED];
    let mut count = 0;
    for (free, _) in free.iter_mut().zip(homes).filter(|(_, home)| **home != 0) {
        *free = true;
        count += 1;
    }
    if count < 3 {
        return Ok(());
    }
    Pairing {
        f,
        first: first as usize,
        base,
        free,
    }
    .run(frequency)
}
