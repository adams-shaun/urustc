use super::*;

// A small array or record is copied a word at a time. When its elements are
// used one by one, a word that was loaded is only cut into parts. Read each
// element at its own place instead, without shifts.
//
// A word that is stored may be put together from elements as well. A later
// load of the whole word would have to wait for several stores, so split a
// store only next to another one, where the elements can make a vector.
const kStoredParts: usize = 4;
const kPartTrees: usize = 8;
/// How many parts may be read behind a branch, if the way there reads one too.
const kLaterParts: u32 = 2;

/// A part of a word that is read: the instruction that yields it, which is a
/// truncation or the shift that leaves the upper bits, and its first bit.
#[derive(Clone, Copy)]
struct Cut {
    word: Value,
    id: InstId,
    first: u64,
    /// Whether another block than that of the load reads it.
    later: bool,
}

impl FieldAccess<'_, '_> {
    /// The upper bits that the shift `inst` leaves of a word, if they are a
    /// part of their own.
    fn upper_part(&self, inst: &Instruction) -> Option<(Value, u64, u32)> {
        let mut first = 0;
        let bits = Self::word_bits(inst.r#type);
        let shifts = inst.op == Opcode::Binary
            && BinaryOp(inst.sub) == BinaryOp::UShr
            && bits != 0
            && inst.ops[0].is(ValueKind::Temp)
            && self.literal(inst.ops[1], bits, &mut first)
            && first < u64::from(bits);
        let width = bits.wrapping_sub(first as u32);
        (shifts && matches!(width, 8 | 16 | 32)).then_some((inst.ops[0], first, width))
    }

    /// Finds the parts of loaded words that are read.
    fn word_cuts(&mut self) -> Result<Vec<Cut>, BadAlloc> {
        let mut cuts: Vec<Cut> = Vec::new();
        // The place in the list of a shift, until a truncation reads it.
        let mut upper: Vec<u32> = Vec::new();
        for n in 0..self.body().layout.len() {
            let block = self.body().layout[n];
            let mut id = self.body().blocks[block as usize].first;
            while let Some(&inst) = chain!(self.body()).get(id as usize) {
                let at = id;
                id = inst.next;
                let (mut bits, mut width, mut first, mut word) = (0, 0, 0, Value::none());
                let mut shift = false;
                if inst.op == Opcode::Convert {
                    if !self.cut_of(&inst, &mut bits, &mut width, &mut first, &mut word)? {
                        continue;
                    }
                } else if let Some((of, low, _)) = self.upper_part(&inst) {
                    (word, first, bits) = (of, low, Self::word_bits(inst.r#type));
                    shift = true;
                } else {
                    continue;
                }
                if self.word_load(word, bits).is_none() {
                    continue;
                }
                let loaded = self.body().temps[word.index as usize].def;
                let cut = Cut {
                    word,
                    id: at,
                    first,
                    later: self.block_of[loaded as usize] != block,
                };
                if shift {
                    if upper.is_empty() {
                        vector::assign(&mut upper, self.uses.len(), kNoId)?;
                    }
                    upper[inst.result as usize] = cuts.len() as u32;
                } else if inst.ops[0] != word
                    && let Some(&k) = upper.get(inst.ops[0].index as usize)
                    && k != kNoId
                {
                    cuts[k as usize] = cut;
                    continue;
                }
                vector::push(&mut cuts, cut)?;
            }
        }
        Ok(cuts)
    }

    /// Replaces the loads of words that are read only in parts. Two halves of
    /// 64 bits cost one shift, which is no more than the second load. A part
    /// that only a later block reads is loaded with the others. That replaces
    /// the cut of a part here, as the tag of an enum.
    fn split_loads(&mut self) -> Result<bool, BadAlloc> {
        let cuts = self.word_cuts()?;
        if cuts.len() < 2 {
            return Ok(false);
        }
        let mut known = Vec::new();
        vector::assign(&mut known, self.uses.len(), (0u32, 0u32, false))?;
        for cut in &cuts {
            let inst = &self.body().instructions[cut.id as usize];
            let width = match self.upper_part(inst) {
                Some((_, _, width)) => width,
                None => Self::word_bits(inst.r#type),
            };
            let (parts, later, narrow) = &mut known[cut.word.index as usize];
            *parts += 1;
            *later += u32::from(cut.later);
            *narrow |= width < 32;
        }
        let mut changed = false;
        for cut in cuts {
            let word = cut.word.index as usize;
            let (parts, later, narrow) = known[word];
            if parts != self.uses[word]
                || parts < if narrow { 2 } else { 3 }
                || later == parts
                || later > kLaterParts
            {
                continue;
            }
            let inst = self.body().instructions[cut.id as usize];
            let at = self.body().temps[word].def;
            let from = match self.upper_part(&inst) {
                Some((_, _, width)) => Self::field_type(width),
                None => inst.r#type,
            };
            let part = self.read_field(at, cut.first, from, true)?;
            let whole = from == inst.r#type;
            let op = if whole { Opcode::Copy } else { Opcode::Convert };
            let mut read = make_instruction(op, inst.r#type);
            if !whole {
                read.sub = ConvertOp::ZExt.0;
                set_convert_source_type(&mut read, from);
            }
            read.result = inst.result;
            read.ops[0] = part;
            read.location = inst.location;
            read.next = self.body().instructions[cut.id as usize].next;
            self.body_mut().instructions[cut.id as usize] = read;
            changed = true;
        }
        Ok(changed)
    }

    /// The four values of 16 bits that make up the word `v`, from the lowest.
    fn stored_parts(&self, v: Value) -> Option<[Value; kStoredParts]> {
        let i64 = Type::scalar(TypeKind::I64);
        let mut parts = [Value::none(); kStoredParts];
        let mut open = [Value::none(); kPartTrees];
        open[0] = v;
        let mut count = 1;
        while count != 0 {
            count -= 1;
            let v = open[count];
            let def = self.producer(v)?;
            if self.uses.get(v.index as usize) != Some(&1) {
                return None;
            }
            if def.op == Opcode::Binary && BinaryOp(def.sub) == BinaryOp::Or && def.r#type == i64 {
                *open.get_mut(count + 1)? = def.ops[1];
                open[count] = def.ops[0];
                count += 2;
                continue;
            }
            let mut first = 0;
            let part = match self.binary(v, BinaryOp::Shl, i64, &mut first) {
                Some(shift) => self.producer(shift.ops[0])?,
                None => def,
            };
            let from = convert_source_type(&part);
            let place = parts.get_mut((first / 16) as usize)?;
            if part.op != Opcode::Convert
                || ConvertOp(part.sub) != ConvertOp::ZExt
                || !matches!(from.kind(), TypeKind::I16 | TypeKind::U16)
                || !first.is_multiple_of(16)
                || !place.is(ValueKind::None)
                || !part.ops[0].is(ValueKind::Temp)
            {
                return None;
            }
            *place = part.ops[0];
        }
        (!parts.iter().any(|v| v.is(ValueKind::None))).then_some(parts)
    }

    /// Replaces the store `id` of a word that was put together for it.
    fn split_store(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let store = self.body().instructions[id as usize];
        if store.r#type.kind() != TypeKind::I64
            || store.flags & IF_VOLATILE.0 != 0
            || !store.ops[1].is(ValueKind::Temp)
        {
            return Ok(false);
        }
        let Some(parts) = self.stored_parts(store.ops[0]) else {
            return Ok(false);
        };
        let u16 = Type::scalar(TypeKind::U16);
        for (k, &part) in parts.iter().enumerate().skip(1) {
            let address =
                self.displaced(block, prev, store.ops[1], 2 * k as u64, store.location)?;
            let mut inst = store;
            inst.r#type = u16;
            inst.flags &= !IF_TYPED.0;
            inst.ops[0] = part;
            inst.ops[1] = address;
            let body = self.c.lent_body_mut();
            let made = append_instruction(&mut *body, inst)?;
            insert_after(body, block, *prev, made);
            *prev = made;
            vector::resize(
                &mut self.block_of,
                self.c.lent_body().instructions.len(),
                block,
            )?;
        }
        let first = &mut self.body_mut().instructions[id as usize];
        first.r#type = u16;
        first.flags &= !IF_TYPED.0;
        first.ops[0] = parts[0];
        Ok(true)
    }

    /// Splits stores of neighbouring words in `block`.
    fn split_stores(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        let mut words: Vec<(Value, i64)> = Vec::new();
        let mut id = self.body().blocks[block as usize].first;
        while let Some(&inst) = chain!(self.body()).get(id as usize) {
            if inst.op == Opcode::Store && inst.r#type.kind() == TypeKind::I64 {
                let at = super::super::loops_cpp::locate_steps(self.body(), inst.ops[1]);
                if at.known && self.stored_parts(inst.ops[0]).is_some() {
                    vector::push(&mut words, (at.root, at.offset))?;
                }
            }
            id = inst.next;
        }
        if words.len() < 2 {
            return Ok(false);
        }
        let mut changed = false;
        let mut prev = kNoId;
        let mut id = self.body().blocks[block as usize].first;
        while let Some(&inst) = chain!(self.body()).get(id as usize) {
            if inst.op == Opcode::Store && inst.r#type.kind() == TypeKind::I64 {
                let at = super::super::loops_cpp::locate_steps(self.body(), inst.ops[1]);
                let beside = at.known
                    && [-8, 8]
                        .iter()
                        .any(|by| words.contains(&(at.root, at.offset.wrapping_add(*by))));
                changed = beside && self.split_store(block, &mut prev, id)? || changed;
            }
            prev = id;
            id = self.body().instructions[id as usize].next;
        }
        Ok(changed)
    }

    fn split_words(&mut self, stores: bool) -> Result<bool, BadAlloc> {
        // A word takes two cuts to be read in parts, and a store four values
        // that were widened, next to another one.
        let (mut loads, mut cuts, mut words, mut widened) = (0, 0, 0, 0);
        for inst in &self.body().instructions {
            match inst.op {
                Opcode::Load => loads += 1,
                Opcode::Store => words += u32::from(inst.r#type.kind() == TypeKind::I64),
                Opcode::Binary => cuts += u32::from(BinaryOp(inst.sub) == BinaryOp::UShr),
                Opcode::Convert if ConvertOp(inst.sub) == ConvertOp::Trunc => cuts += 1,
                Opcode::Convert if ConvertOp(inst.sub) == ConvertOp::ZExt => widened += 1,
                _ => {}
            }
        }
        let stores = stores && words >= 2 && widened >= 2 * kStoredParts;
        if !stores && (loads == 0 || cuts < 2) {
            return Ok(false);
        }
        map_instruction_blocks(self.c.lent_body(), &mut self.block_of)?;
        count_uses(self.c.lent_body(), &mut self.uses)?;
        let mut changed = self.split_loads()?;
        for n in 0..if stores { self.body().layout.len() } else { 0 } {
            let block = self.body().layout[n];
            changed = self.split_stores(block)? || changed;
        }
        Ok(changed)
    }
}

pub(in super::super) static SPLIT_WORDS: PassFunction = PassFunction {
    run: |context| FieldAccess::new(context).split_words(false),
};
pub(in super::super) static SPLIT_LANE_WORDS: PassFunction = PassFunction {
    run: |context| FieldAccess::new(context).split_words(true),
};
