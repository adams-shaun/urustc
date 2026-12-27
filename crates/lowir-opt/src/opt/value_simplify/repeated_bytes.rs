//! One byte written to every place of a word.
//!
//! `[b; 8]` read as an integer starts as eight stores into a slot. Once the
//! slot is a value, each store is an `and` that clears one byte and an `or`
//! that sets it. All of them together are a product.

use super::*;

/// The values that are looked at for one word: twice the steps of the longest.
const BYTE_STEPS: u32 = 40;

/// What is known of the bytes of a value, a bit for each.
#[derive(Clone, Copy, Default, PartialEq)]
struct Bytes {
    /// These are the byte that is looked for.
    set: u8,
    /// These are zero.
    zero: u8,
}

impl Simplifier<'_, '_> {
    /// Makes the `or` instruction `id` a product if every byte of it is the
    /// low byte of one value, which is no larger than that byte.
    pub(super) fn repeated_byte(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let inst = *self.inst(id);
        let ty = inst.r#type;
        let width = storage_bytes(ty);
        if width != 4 && width != 8 {
            return Ok(false);
        }
        // The byte with the greatest place is the last one that is set.
        let top = 8 * (width - 1);
        let last = inst.ops[..2].iter().find_map(|&v| {
            let shift = self.producer_view(v)?;
            (shift.op == Opcode::Binary
                && BinaryOp(shift.sub) == BinaryOp::Shl
                && self.integer_part(shift.ops[1]) == Some(top)
                && shift.ops[0].is(ValueKind::Temp))
            .then_some(shift.ops[0])
        });
        let Some(byte) = last else {
            return Ok(false);
        };
        let all = Bytes {
            set: (0xff_u32 >> (8 - width)) as u8,
            zero: 0,
        };
        if self.bytes_of(Value::temp(inst.result), byte, width, &mut { BYTE_STEPS }) != all
            || self.possible_bits(byte, ty, 0) > 0xff
        {
            return Ok(false);
        }
        let ones = (u64::MAX / 0xff) >> (8 * (8 - width));
        let ones = self.literal(integer_constant(ty, Literal { low: ones, high: 0 }))?;
        for v in &inst.ops[..2] {
            self.count_reader(*v, Value::none());
        }
        self.count_reader(Value::none(), byte);
        let product = self.inst_mut(id);
        product.sub = BinaryOp::Mul.0;
        product.flags = 0;
        product.ops[..2].copy_from_slice(&[byte, ones]);
        self.changed = true;
        Ok(true)
    }

    fn integer_part(&self, v: Value) -> Option<u64> {
        (v.is(ValueKind::Integer)).then(|| self.body().literals[v.index as usize].low)
    }

    /// Which of the `width` bytes of `v` are `byte` and which are zero, as far
    /// as `steps` values tell.
    fn bytes_of(&self, v: Value, byte: Value, width: u64, steps: &mut u32) -> Bytes {
        let all = (0xff_u32 >> (8 - width)) as u8;
        if v == byte {
            return Bytes {
                set: 1,
                zero: all & !1,
            };
        }
        let Some(left) = steps.checked_sub(1) else {
            return Bytes::default();
        };
        *steps = left;
        let Some(inst) = self.producer_view(v) else {
            return Bytes::default();
        };
        if inst.op != Opcode::Binary || storage_bytes(inst.r#type) != width {
            return Bytes::default();
        }
        let [x, y] = [inst.ops[0], inst.ops[1]];
        match (BinaryOp(inst.sub), self.integer_part(y)) {
            (BinaryOp::Or, None) => {
                let a = self.bytes_of(x, byte, width, steps);
                let b = self.bytes_of(y, byte, width, steps);
                Bytes {
                    set: a.set & (b.set | b.zero) | b.set & (a.set | a.zero),
                    zero: a.zero & b.zero,
                }
            }
            (BinaryOp::And, Some(mask)) => {
                let a = self.bytes_of(x, byte, width, steps);
                let part = |n: u64| (mask >> (8 * n)) as u8;
                let places = |such: fn(u8) -> bool| {
                    (0..width).fold(0, |places, n| places | u8::from(such(part(n))) << n)
                };
                Bytes {
                    set: a.set & places(|part| part == 0xff),
                    zero: a.zero | places(|part| part == 0),
                }
            }
            (BinaryOp::Shl, Some(by)) if by.is_multiple_of(8) && by < 8 * width => {
                let a = self.bytes_of(x, byte, width, steps);
                let by = by / 8;
                Bytes {
                    set: a.set << by & all,
                    zero: (a.zero << by | ((1 << by) - 1)) & all,
                }
            }
            _ => Bytes::default(),
        }
    }
}
