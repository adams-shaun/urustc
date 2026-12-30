//! A vector load of an object whose parts are known as scalars.
//!
//! A program builds a vector of scalars in memory: it stores each lane of an
//! array and loads the whole. The processor cannot give that load the bytes
//! of several stores that have not reached the cache, so the load waits for
//! all of them. Here the scalars go to registers and are joined there, and
//! the stores of a private object have no reader left. Known lanes join to
//! known halves, of which `vector_literals` makes one constant.

use super::super::loops_cpp::locate;
use super::super::vector_lanes_h::make_lane_instruction;
use super::*;

/// The bytes of half a vector.
const HALF: u64 = 8;

/// Where the next instruction goes.
struct Place {
    block: BlockId,
    after: InstId,
    location: u32,
}

impl<'a, 'ctx> MemoryForwarding<'a, 'ctx> {
    /// Makes the vector that load `id` reads at `at` of the scalars known
    /// there, when each has four or eight bytes. The last operation takes
    /// the load's place. Whether it did.
    #[inline(never)]
    pub(super) fn joined_load(
        &mut self,
        (block, prev, id): (BlockId, InstId, InstId),
        load: &Instruction,
        at: AddressFacts,
    ) -> Result<bool, BadAlloc> {
        let mut parts = [MovedPart {
            offset: 0,
            r#type: Type::scalar(TypeKind::Void),
            value: Value::none(),
            written: false,
            recent: false,
        }; kWholeCopyStores];
        let count = self.tile_parts(at, 2 * HALF, true, &mut parts);
        let parts = &mut parts[..count.min(kWholeCopyStores)];
        let scalar = |part: &MovedPart| {
            !part.r#type.is_pointer() && matches!(storage_bytes(part.r#type), 4 | HALF)
        };
        // Of parts that were only loaded, the whole can be loaded as well.
        if !parts.iter().any(|part| part.written) || !parts.iter().all(scalar) {
            return self.known_load((block, prev, id), load, at);
        }
        for part in parts.iter_mut() {
            part.value = self.resolved(part.value);
        }
        // Stores from before a loop have reached the cache, and a join in the
        // loop would run each time round.
        let recent = parts.iter().any(|part| part.written && part.recent);
        if !recent && !parts.iter().all(|part| part.value.is_literal()) {
            return Ok(false);
        }
        let Some(middle) = parts.iter().position(|part| part.offset == HALF) else {
            return Ok(false);
        };
        let float = |part: &MovedPart| part.r#type.is_float();
        let join = match parts.iter().all(float) {
            true => VectorOp::Movlhps,
            false => VectorOp::Punpcklqdq,
        };
        let (low, high) = parts.split_at(middle);
        let whole = match (low, high) {
            ([low], [high]) => {
                crate::compat::cpp_try!(self.loaded_whole(block, low.value, high.value))
            }
            _ => None,
        };
        if let Some(whole) = whole {
            if let Some(slot) = self.body_mut().instructions.get_mut(id as usize) {
                slot.op = Opcode::Copy;
                slot.flags = 0;
                slot.ops[0] = whole;
            }
            self.uses_counted = false;
            increment_loads(self.c.stats);
            self.changed = true;
            return Ok(true);
        }
        let place = &mut Place {
            block,
            after: prev,
            location: load.location,
        };
        let mut last = crate::compat::cpp_try!(self.joined_half(place, low));
        // A half made of scalars has zeros above it.
        if self.known_bits(high) != Some(0) {
            let low = crate::compat::cpp_try!(self.placed(place, last));
            let high = crate::compat::cpp_try!(self.joined_half(place, high));
            let high = crate::compat::cpp_try!(self.placed(place, high));
            let body = &mut *self.c.body;
            last = crate::compat::cpp_try!(make_lane_instruction(body, join, low, high, -1));
        }
        last.result = load.result;
        last.next = load.next;
        last.location = load.location;
        if let Some(slot) = self.body_mut().instructions.get_mut(id as usize) {
            *slot = last;
        }
        self.uses_counted = false;
        increment_loads(self.c.stats);
        self.changed = true;
        Ok(true)
    }

    /// Makes the vector that load `id` reads at `at` a constant when all of
    /// its bytes are known, in scalars of any size: an array of equal small
    /// numbers has more lanes than registers should be joined from.
    fn known_load(
        &mut self,
        (block, prev, id): (BlockId, InstId, InstId),
        load: &Instruction,
        at: AddressFacts,
    ) -> Result<bool, BadAlloc> {
        let Some([low, high]) = self.known_halves(at) else {
            return Ok(false);
        };
        let place = &mut Place {
            block,
            after: prev,
            location: load.location,
        };
        let mut last = crate::compat::cpp_try!(self.known_half(low));
        if high != 0 {
            let low = crate::compat::cpp_try!(self.placed(place, last));
            let high = crate::compat::cpp_try!(self.known_half(high));
            let high = crate::compat::cpp_try!(self.placed(place, high));
            let body = &mut *self.c.body;
            let join = VectorOp::Punpcklqdq;
            last = crate::compat::cpp_try!(make_lane_instruction(body, join, low, high, -1));
        }
        last.result = load.result;
        last.next = load.next;
        last.location = load.location;
        if let Some(slot) = self.body_mut().instructions.get_mut(id as usize) {
            *slot = last;
        }
        self.uses_counted = false;
        increment_loads(self.c.stats);
        self.changed = true;
        Ok(true)
    }

    /// The two halves of the vector at `at`, when scalars that are known
    /// there make up all of it.
    fn known_halves(&self, at: AddressFacts) -> Option<[u64; 2]> {
        let mut halves = [0u64; 2];
        let mut known = 0u32;
        for entry in self.store.live_values() {
            let found = &entry.known;
            if found.at.index != at.index
                || found.at.base != at.base
                || found.generation != self.generation
            {
                continue;
            }
            let offset = found.at.offset.wrapping_sub(at.offset);
            let bytes = storage_bytes(found.r#type);
            if !(0..16).contains(&offset) || !matches!(bytes, 1 | 2 | 4 | 8) {
                continue;
            }
            let value = self.resolved(found.value);
            let first = offset as u32;
            // One that lies across the middle or the end is left out.
            if !value.is_literal() || first % 8 + bytes as u32 > 8 {
                continue;
            }
            let literal = self.body().literals.get(value.index as usize)?;
            let mask = u64::MAX >> (64 - 8 * bytes);
            let half = halves.get_mut(first as usize / 8)?;
            *half |= (literal.low & mask) << (8 * (first % 8));
            known |= ((1 << bytes) - 1) << first;
        }
        (known == 0xffff).then_some(halves)
    }

    /// The vector with `bits` as its low half, and zeros above.
    fn known_half(&mut self, bits: u64) -> Result<Instruction, BadAlloc> {
        let bits = normalize_integer(Type::scalar(TypeKind::I64), Literal { low: bits, high: 0 });
        let body = &mut *self.c.body;
        let bits = crate::compat::cpp_try!(integer_value(body, bits));
        make_lane_instruction(body, VectorOp::Fromi64, bits, Value::none(), -1)
    }

    /// The two halves as one vector, when they were loaded one next to the
    /// other. The copy of a vector is often made of two words, and one load
    /// takes the place of two loads and three moves.
    fn loaded_whole(
        &mut self,
        block: BlockId,
        low: Value,
        high: Value,
    ) -> Result<Option<Value>, BadAlloc> {
        let body = self.body();
        let load = |v: Value| {
            let id = body.temps.get(v.index as usize)?.def;
            let inst = body.instructions.get(id as usize)?;
            let plain = v.is(ValueKind::Temp)
                && inst.op == Opcode::Load
                && inst.flags & IF_VOLATILE.0 == 0
                && storage_bytes(inst.r#type) == HALF;
            plain.then_some((id, *inst))
        };
        let (Some((first, low)), Some((second, high))) = (load(low), load(high)) else {
            return Ok(None);
        };
        let (from, to) = (locate(body, low.ops[0]), locate(body, high.ops[0]));
        if !from.known
            || !to.known
            || from.root != to.root
            || to.offset - from.offset != HALF as i64
        {
            return Ok(None);
        }
        let ty = Type::scalar(TypeKind::V128);
        let last = if crate::compat::cpp_try!(self.kept_between(first, second, low.ops[0], ty)) {
            second
        } else if crate::compat::cpp_try!(self.kept_between(second, first, low.ops[0], ty)) {
            first
        } else {
            return Ok(None);
        };
        let mut whole = make_instruction(Opcode::Load, ty);
        whole.ops[0] = low.ops[0];
        // No load ends its block, so any block will do here.
        let place = &mut Place {
            block,
            after: last,
            location: low.location,
        };
        self.placed(place, whole).map(Some)
    }

    /// Whether `end` comes soon after `id` in its block, and nothing between
    /// the two changes the `ty` at `address`.
    fn kept_between(
        &mut self,
        mut id: InstId,
        end: InstId,
        address: Value,
        ty: Type,
    ) -> Result<bool, BadAlloc> {
        const REACH: usize = 8;
        let at = self.facts_of(address);
        let key = Self::key_of_facts(at, address, ty);
        for _ in 0..REACH {
            id = self.body().instructions[id as usize].next;
            if id == end {
                return Ok(true);
            }
            let Some(&inst) = self.body().instructions.get(id as usize) else {
                break;
            };
            if may_write_memory(self.c.program(), &inst)
                && crate::compat::cpp_try!(self.may_clobber(&inst, &key, &at, ty, false))
            {
                break;
            }
        }
        Ok(false)
    }

    /// `v`, or what replaced it.
    fn resolved(&self, mut v: Value) -> Value {
        while v.is(ValueKind::Temp)
            && let Some(&other) = self.repl.get(v.index as usize)
            && !other.is(ValueKind::None)
        {
            v = other;
        }
        v
    }

    /// The bits of the scalars `parts`, of eight bytes together, when all
    /// are known.
    fn known_bits(&self, parts: &[MovedPart]) -> Option<u64> {
        let mut bits = 0;
        for part in parts {
            if !part.value.is_literal() {
                return None;
            }
            let literal = self.body().literals.get(part.value.index as usize)?;
            bits |= match storage_bytes(part.r#type) {
                4 => (literal.low & 0xffff_ffff) << (8 * (part.offset % HALF)),
                _ => literal.low,
            };
        }
        Some(bits)
    }

    /// The operation whose result has the scalars `parts` as its low eight
    /// bytes, and zeros above.
    fn joined_half(
        &mut self,
        place: &mut Place,
        parts: &[MovedPart],
    ) -> Result<Instruction, BadAlloc> {
        if let Some(bits) = self.known_bits(parts) {
            return self.known_half(bits);
        }
        if let [whole] = parts {
            let op = match whole.r#type.is_float() {
                true => VectorOp::Fromf64,
                false => VectorOp::Fromi64,
            };
            return make_lane_instruction(&mut self.c.body, op, whole.value, Value::none(), -1);
        }
        let mut words = [Value::none(); 2];
        let mut op = VectorOp::Unpcklps;
        for (word, part) in words.iter_mut().zip(parts) {
            let mut value = part.value;
            let mut from = VectorOp::Fromf32;
            if !part.r#type.is_float() {
                op = VectorOp::Punpckldq;
                from = VectorOp::Fromi32;
                if value.is(ValueKind::Integer) {
                    let literal = self.known_bits(&[MovedPart { offset: 0, ..*part }]);
                    let literal = Literal {
                        low: literal.unwrap_or(0),
                        high: 0,
                    };
                    let literal = normalize_integer(Type::scalar(TypeKind::I32), literal);
                    value = crate::compat::cpp_try!(integer_value(self.body_mut(), literal));
                } else if part.r#type.kind() != TypeKind::I32 {
                    let mut copy = make_instruction(Opcode::Copy, Type::scalar(TypeKind::I32));
                    copy.ops[0] = value;
                    value = crate::compat::cpp_try!(self.placed(place, copy));
                }
            }
            let body = &mut *self.c.body;
            let inst = make_lane_instruction(body, from, value, Value::none(), -1);
            *word = crate::compat::cpp_try!(self.placed(place, crate::compat::cpp_try!(inst)));
        }
        make_lane_instruction(&mut self.c.body, op, words[0], words[1], -1)
    }

    /// The result of `inst`, put at `place`, which moves behind it.
    fn placed(&mut self, place: &mut Place, mut inst: Instruction) -> Result<Value, BadAlloc> {
        inst.location = place.location;
        let body = &mut *self.c.body;
        let id = crate::compat::cpp_try!(append_instruction(body, inst));
        let result = crate::compat::cpp_try!(append_temp(body, inst.r#type, id));
        if let Some(placed) = body.instructions.get_mut(id as usize) {
            placed.result = result;
        }
        insert_after(body, place.block, place.after, id);
        place.after = id;
        let temps = body.temps.len();
        crate::compat::cpp_try!(vector::resize(&mut self.repl, temps, Value::none()));
        crate::compat::cpp_try!(vector::resize(
            &mut self.address,
            temps,
            AddressFacts::default(),
        ));
        Ok(Value::temp(result))
    }
}
