use super::*;

// A slice on a 32-bit target is an address and a length, an iterator an
// address and an end: two numbers of 32 bits, which the frontend passes as one
// of 64. WebAssembly has registers for both kinds, so take apart only what is
// a pair. The parts then need no shifts and masks, and each is loaded from its
// own place: a load of 64 bits waits until both halves are written if they
// were stored one by one.
//
// All values that flow into each other are split, or none. The gains below
// are in instructions.
const kPack: i32 = 4;
const kUnpack: i32 = 3;
const kNever: i32 = 1 << 20;

/// The halves of a value that are zero.
#[derive(Clone, Copy)]
struct ZeroHalves {
    lo: bool,
    hi: bool,
}

fn root(group: &mut [u32], mut v: u32) -> u32 {
    while group[v as usize] != v {
        let up = group[group[v as usize] as usize];
        group[v as usize] = up;
        v = up;
    }
    v
}

impl WideIntegers<'_, '_> {
    /// Whether `v` is a number of 64 bits. The result of a comparison has that
    /// type as well.
    fn whole_number(&self, v: Value) -> bool {
        let body = self.body();
        if !v.is(ValueKind::Temp) || r!(body, temps, v.index).r#type != self.whole {
            return false;
        }
        let def = r!(body, temps, v.index).def;
        if def == kNoId {
            return true;
        }
        let def = &r!(body, instructions, def);
        def.r#type == self.whole && !is_compare(def.op) && def.op != Opcode::AtomicCompareExchange
    }

    fn half_bits(&self) -> u32 {
        integer_bits(self.half.kind())
    }

    /// Whether the halves of `v` are known, or can be computed from it.
    fn has_halves(&self, v: Value) -> bool {
        v.is(ValueKind::Integer)
            || self.whole_number(v)
            || (v.is(ValueKind::Temp) && r!(self.body(), temps, v.index).r#type.is_pointer())
    }

    /// An address or number of 32 bits as `half`.
    pub(super) fn number(&mut self, v: Value) -> Result<Value, BadAlloc> {
        if v.is(ValueKind::Temp) && r!(self.body(), temps, v.index).r#type == self.half {
            return Ok(v);
        }
        let mut copy = make_instruction(Opcode::Copy, self.half);
        copy.ops[0] = v;
        self.emit(copy, self.half)
    }

    /// The halves of a value that stays whole.
    pub(super) fn unpack(&mut self, v: Value) -> Result<Pair, BadAlloc> {
        if !self.whole_number(v) {
            return Ok(Pair {
                lo: self.number(v)?,
                hi: self.literal(0)?,
            });
        }
        let lo = self.convert(ConvertOp::Trunc, self.half, self.whole, v)?;
        let mut down = make_instruction(Opcode::Binary, self.whole);
        down.sub = BinaryOp::UShr.0;
        down.ops[0] = v;
        down.ops[1] = self.literal(self.bits)?;
        let upper = self.emit(down, self.whole)?;
        let hi = self.convert(ConvertOp::Trunc, self.half, self.whole, upper)?;
        Ok(Pair { lo, hi })
    }

    /// Like `select`, for the results of comparisons.
    pub(super) fn choose_truth(
        &mut self,
        test: Value,
        a: Value,
        b: Value,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Select, self.whole);
        inst.ops = [test, a, b];
        self.emit(inst, self.whole)
    }

    fn half_shift(&self, inst: &Instruction) -> Option<u64> {
        let v = inst.ops[1];
        (v.is(ValueKind::Integer))
            .then(|| r!(self.body(), literals, v.index).low)
            .filter(|count| (32..64).contains(count))
    }

    /// Whether the halves of the result come from the halves of the operands.
    pub(super) fn passes_halves(&self, inst: &Instruction) -> bool {
        inst.r#type == self.whole
            && match inst.op {
                Opcode::Phi | Opcode::Select | Opcode::Copy | Opcode::Const => true,
                Opcode::Load => inst.flags & IF_VOLATILE.0 == 0,
                Opcode::Binary => match BinaryOp(inst.sub) {
                    BinaryOp::And | BinaryOp::Or | BinaryOp::Xor => true,
                    BinaryOp::Shl | BinaryOp::UShr => self.half_shift(inst).is_some(),
                    _ => false,
                },
                Opcode::Convert => {
                    let op = ConvertOp(inst.sub);
                    let from = convert_source_type(inst);
                    (op == ConvertOp::ZExt || op == ConvertOp::SExt)
                        && from.is_integer()
                        && from != self.whole
                }
                _ => false,
            }
    }

    /// Whether `inst` reads halves of its operands and has another result.
    pub(super) fn reads_halves(&self, inst: &Instruction) -> bool {
        match inst.op {
            // The bits of a floating-point number are not a pair.
            Opcode::Copy => {
                inst.r#type.is_pointer() || integer_bits(inst.r#type.kind()) == self.half_bits()
            }
            Opcode::Convert => {
                ConvertOp(inst.sub) == ConvertOp::Trunc
                    && convert_source_type(inst) == self.whole
                    && inst.r#type.is_integer()
            }
            Opcode::Compare => {
                inst.r#type == self.whole && inst.ops[..2].iter().all(|v| self.has_halves(*v))
            }
            Opcode::Store => inst.r#type == self.whole && inst.flags & IF_VOLATILE.0 == 0,
            _ => false,
        }
    }

    fn zero_halves(&self, v: Value, depth: u32) -> ZeroHalves {
        let none = ZeroHalves {
            lo: false,
            hi: false,
        };
        let body = self.body();
        if v.is(ValueKind::Integer) {
            let bits = r!(body, literals, v.index).low;
            return ZeroHalves {
                lo: bits as u32 == 0,
                hi: bits >> 32 == 0,
            };
        }
        if !v.is(ValueKind::Temp) || depth == 0 || r!(body, temps, v.index).def == kNoId {
            return none;
        }
        let def = &r!(body, instructions, r!(body, temps, v.index).def);
        if def.r#type != self.whole {
            return none;
        }
        let upper = ZeroHalves {
            lo: false,
            hi: true,
        };
        match def.op {
            Opcode::Convert if ConvertOp(def.sub) == ConvertOp::ZExt => upper,
            Opcode::Copy if !self.whole_number(def.ops[0]) => upper,
            Opcode::Copy => self.zero_halves(def.ops[0], depth - 1),
            Opcode::Binary => {
                let op = BinaryOp(def.sub);
                if self.half_shift(def).is_some() && op == BinaryOp::UShr {
                    return upper;
                }
                if self.half_shift(def).is_some() && op == BinaryOp::Shl {
                    return ZeroHalves {
                        lo: true,
                        hi: false,
                    };
                }
                let a = self.zero_halves(def.ops[0], depth - 1);
                let b = self.zero_halves(def.ops[1], depth - 1);
                match op {
                    BinaryOp::And => ZeroHalves {
                        lo: a.lo || b.lo,
                        hi: a.hi || b.hi,
                    },
                    BinaryOp::Or | BinaryOp::Xor => ZeroHalves {
                        lo: a.lo && b.lo,
                        hi: a.hi && b.hi,
                    },
                    _ => none,
                }
            }
            _ => none,
        }
    }

    /// What a split of its result saves at `inst`, which passes halves on.
    fn passing_gain(&self, inst: &Instruction) -> i32 {
        match inst.op {
            Opcode::Phi | Opcode::Select | Opcode::Load => -1,
            Opcode::Copy => i32::from(!self.whole_number(inst.ops[0])),
            Opcode::Convert if ConvertOp(inst.sub) == ConvertOp::ZExt => {
                i32::from(integer_bits(convert_source_type(inst).kind()) == 32)
            }
            Opcode::Convert => -1,
            Opcode::Binary => {
                let op = BinaryOp(inst.sub);
                if op == BinaryOp::Shl || op == BinaryOp::UShr {
                    return i32::from(self.half_shift(inst) == Some(32));
                }
                let a = self.zero_halves(inst.ops[0], 3);
                let b = self.zero_halves(inst.ops[1], 3);
                let ones = |half: u32| {
                    inst.ops.iter().take(2).any(|v| {
                        op == BinaryOp::And
                            && v.is(ValueKind::Integer)
                            && (r!(self.body(), literals, v.index).low >> half) as u32 == u32::MAX
                    })
                };
                let lo = !(a.lo || b.lo || ones(0));
                let hi = !(a.hi || b.hi || ones(32));
                1 - i32::from(lo) - i32::from(hi)
            }
            _ => 0,
        }
    }

    /// Finds the values to split. Returns whether there are any.
    pub(super) fn choose_pairs(&mut self) -> Result<bool, BadAlloc> {
        let body = self.body();
        let temps = body.temps.len();
        let mut group = Vec::new();
        vector::assign(&mut group, temps, 0u32)?;
        for (k, v) in group.iter_mut().enumerate() {
            *v = k as u32;
        }
        let mut gains = Vec::new();
        vector::assign(&mut gains, temps, 0i32)?;
        let mut packed = false;
        for &b in &body.layout {
            let mut i = r!(body, blocks, b).first;
            while i != kNoId {
                let inst = &r!(body, instructions, i);
                i = inst.next;
                packed |= inst.op == Opcode::Binary && inst.r#type == self.whole;
                if inst.op == Opcode::Convert || !self.passes_halves(inst) {
                    continue;
                }
                let result = inst.result;
                let mut join = |v: Value| {
                    if self.whole_number(v) {
                        let (a, b) = (root(&mut group, result), root(&mut group, v.index));
                        group[a as usize] = b;
                    } else if !self.has_halves(v) {
                        // A truth value, for example.
                        gains[result as usize] -= kNever;
                    }
                };
                match inst.op {
                    Opcode::Load => {}
                    Opcode::Select => inst.ops[1..3].iter().for_each(|v| join(*v)),
                    Opcode::Phi => {
                        for k in (0..inst.extra_count).step_by(2) {
                            join(r!(body, operands, inst.extra_first + k + 1));
                        }
                    }
                    _ => inst.ops[..2].iter().for_each(|v| join(*v)),
                }
            }
        }
        if !packed {
            return Ok(false);
        }
        for t in 0..body.parameter_count {
            gains[t as usize] -= kUnpack;
        }
        for &b in &body.layout {
            let mut i = r!(body, blocks, b).first;
            while i != kNoId {
                let inst = &r!(body, instructions, i);
                i = inst.next;
                if self.passes_halves(inst) {
                    gains[inst.result as usize] += self.passing_gain(inst);
                    if inst.op == Opcode::Select && self.whole_number(inst.ops[0]) {
                        gains[inst.ops[0].index as usize] -= 2;
                    }
                    continue;
                }
                if inst.result != kNoId && self.whole_number(Value::temp(inst.result)) {
                    gains[inst.result as usize] -= kUnpack;
                }
                let reads = self.reads_halves(inst);
                let mut place = 0;
                for_each_operand_const(body, inst, |v| {
                    place += 1;
                    if !self.whole_number(*v) {
                        return Ok::<(), BadAlloc>(());
                    }
                    gains[v.index as usize] += match inst.op {
                        Opcode::Store if reads && place == 1 => -1,
                        Opcode::Copy if reads => 1,
                        Opcode::Convert if reads => {
                            i32::from(integer_bits(inst.r#type.kind()) == 32)
                        }
                        Opcode::Compare if reads => {
                            let equality = matches!(
                                ComparePredicate(inst.sub),
                                ComparePredicate::Eq | ComparePredicate::Ne
                            );
                            let known = inst.ops[..2].iter().any(|v| v.is(ValueKind::Integer));
                            -2 - i32::from(!equality) - i32::from(!known)
                        }
                        Opcode::Index if place == 2 => 1,
                        Opcode::Branch => -2,
                        _ => -kPack,
                    };
                    Ok(())
                })?;
            }
        }
        for t in 0..temps {
            let at = root(&mut group, t as u32) as usize;
            if at != t {
                gains[at] = gains[at].saturating_add(gains[t]);
            }
        }
        let mut chosen = Vec::new();
        vector::assign(&mut chosen, temps, false)?;
        let mut any = false;
        for (t, chosen) in chosen.iter_mut().enumerate() {
            *chosen = gains[root(&mut group, t as u32) as usize] > 0
                && self.whole_number(Value::temp(t as u32));
            any |= *chosen;
        }
        self.chosen = Some(chosen);
        Ok(any)
    }
}
