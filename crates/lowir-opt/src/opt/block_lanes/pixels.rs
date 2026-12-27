use super::*;

// A pixel is a word of four bytes, and its channels are computed in 16 bits.
// So a block takes byte k of eight words in turn, or puts eight words together
// from four such rows of bytes. Both are a few vector operations, where one
// scalar value for each byte would leave the computation between them scalar.
const kPixels: usize = 8;
const kChannels: usize = 4;
const kWordTrees: usize = 8;
/// What it takes to put one word together, and how much less for each byte that
/// is constant.
const kPixelCost: i32 = 11;
const kFixedByte: i32 = 3;
/// What it takes to store eight words at once.
const kWordCost: i32 = 10;

/// Whether the upper half of the 16-bit value `v` is zero.
fn fits_byte(body: &FunctionBody, v: Value) -> bool {
    let def = body.temps.get(v.index as usize).map_or(kNoId, |t| t.def);
    let Some(def) = body.instructions.get(def as usize) else {
        return false;
    };
    let by = |v: Value| {
        v.is(ValueKind::Integer)
            .then(|| body.literals[v.index as usize].low)
    };
    v.is(ValueKind::Temp)
        && def.op == Opcode::Binary
        && by(def.ops[1]).is_some_and(|by| match BinaryOp(def.sub) {
            BinaryOp::UShr => (8..16).contains(&by),
            BinaryOp::And => by <= 0xff,
            _ => false,
        })
}

/// The bytes that make up the word `v`, from the lowest, each as a value of 8
/// or 16 bits. A byte without a value is the one of the constant.
fn bytes_of_word(body: &FunctionBody, v: Value, word: Type) -> Option<([Value; kChannels], u32)> {
    let producer = |v: Value| -> Option<&Instruction> {
        let def = body.temps.get(v.index as usize).map(|t| t.def)?;
        (v.is(ValueKind::Temp) && def != kNoId).then(|| &body.instructions[def as usize])
    };
    let mut bytes = [Value::none(); kChannels];
    let mut open = [Value::none(); kWordTrees];
    open[0] = v;
    let mut fixed = 0;
    let mut count = 1;
    while count != 0 {
        count -= 1;
        if open[count].is(ValueKind::Integer) {
            fixed |= body.literals[open[count].index as usize].low as u32;
            continue;
        }
        let mut def = producer(open[count])?;
        if def.op == Opcode::Binary && BinaryOp(def.sub) == BinaryOp::Or && def.r#type == word {
            *open.get_mut(count + 1)? = def.ops[1];
            open[count] = def.ops[0];
            count += 2;
            continue;
        }
        let mut first = 0;
        if def.op == Opcode::Binary
            && BinaryOp(def.sub) == BinaryOp::Shl
            && def.r#type == word
            && def.ops[1].is(ValueKind::Integer)
        {
            first = body.literals[def.ops[1].index as usize].low;
            def = producer(def.ops[0])?;
        }
        let at = bytes.get_mut((first / 8) as usize)?;
        if def.op != Opcode::Convert
            || ConvertOp(def.sub) != ConvertOp::ZExt
            || !(lane_bytes(convert_source_type(def)) == 1
                || (lane_bytes(convert_source_type(def)) == 2 && fits_byte(body, def.ops[0])))
            || !first.is_multiple_of(8)
            || !at.is(ValueKind::None)
        {
            return None;
        }
        *at = def.ops[0];
    }
    let clear = bytes
        .iter()
        .zip(fixed.to_le_bytes())
        .all(|(v, fixed)| v.is(ValueKind::None) || fixed == 0);
    clear.then_some((bytes, fixed))
}

impl BlockLanes<'_, '_> {
    /// The place that the byte `v` is loaded from in this block.
    fn byte_load(&self, b: BlockId, v: Value) -> Option<(InstId, Located)> {
        let body = self.body();
        if !self.same_block(b, v) {
            return None;
        }
        let id = body.temps[v.index as usize].def;
        let inst = &body.instructions[id as usize];
        let at = (inst.op == Opcode::Load
            && inst.flags & IF_VOLATILE.0 == 0
            && lane_bytes(inst.r#type) == 1)
            .then(|| locate_steps(body, inst.ops[0]))?;
        at.known.then_some((id, at))
    }

    /// An access before `last` in the block of the byte at `offset` from
    /// `root`, so that this byte can be read. With `starts`, only one that
    /// starts there. A call in between could free the object.
    fn access_of(
        &self,
        b: BlockId,
        root: Value,
        offset: i64,
        last: InstId,
        starts: bool,
    ) -> Option<InstId> {
        let body = self.body();
        let mut found = None;
        let mut id = body.blocks[b as usize].first;
        while id != kNoId && id != last {
            let inst = &body.instructions[id as usize];
            let address = match inst.op {
                Opcode::Load => inst.ops[0],
                Opcode::Store => inst.ops[1],
                _ => Value::none(),
            };
            if !address.is(ValueKind::None) && inst.flags & IF_VOLATILE.0 == 0 {
                let at = locate_steps(body, address);
                let within = offset.wrapping_sub(at.offset);
                if at.known
                    && at.root == root
                    && (0..storage_bytes(inst.r#type) as i64).contains(&within)
                    && (within == 0 || !starts)
                {
                    found = found.or(Some(id));
                }
            } else if !self.quiet(inst) {
                found = None;
            }
            id = inst.next;
        }
        found
    }

    /// A row of eight bytes that lie one, two or four bytes apart in memory:
    /// the node for the vector that has them in lanes of 16 bits, or none.
    pub(super) fn byte_row(
        &mut self,
        b: BlockId,
        bytes: &[Value; kMaxLanes],
        stores: &[Stored],
        first: usize,
        last: InstId,
    ) -> Result<Option<i32>, BadAlloc> {
        let (Some((_, start)), Some((_, next))) =
            (self.byte_load(b, bytes[0]), self.byte_load(b, bytes[1]))
        else {
            return Ok(None);
        };
        let step = next.offset.wrapping_sub(start.offset);
        if !matches!(step, 1 | 2 | 4) {
            return Ok(None);
        }
        for (lane, &byte) in bytes.iter().enumerate() {
            let Some((id, at)) = self.byte_load(b, byte) else {
                return Ok(None);
            };
            if at.root != start.root
                || at.offset != start.offset.wrapping_add(lane as i64 * step)
                || !self.load_moves(id, stores, first, last)?
            {
                return Ok(None);
            }
        }
        // The vectors start at the word that holds the first byte. They can
        // be read as a whole if the block has accessed the last byte as well.
        // Without an access to the start of a word, start at the byte itself.
        for channel in [start.offset.rem_euclid(step), 0] {
            let base = start.offset.wrapping_sub(channel);
            let end = base.wrapping_add(8 * step - 1);
            if let Some(from) = self.access_of(b, start.root, base, last, true)
                && self.access_of(b, start.root, end, last, false).is_some()
            {
                let index = self.add_gather(bytes)?;
                let node = &mut self.nodes[index as usize];
                node.kind = NodeKind::Row;
                node.immediate = (8 * channel) as i32;
                node.left = step as i32;
                node.right = from as i32;
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    /// How many instructions a row of bytes takes. The rows for the other
    /// bytes of the same words share the loads.
    pub(super) fn row_cost(node: &Node) -> i32 {
        match node.left {
            4 => 6,
            _ => 2,
        }
    }

    /// Emits the vector of a row of bytes. The upper half of each lane is zero
    /// if `clean`, and may be anything else otherwise.
    pub(super) fn make_row(&mut self, node: &Node, clean: bool) -> Result<Value, BadAlloc> {
        let v128 = Type::scalar(TypeKind::V128);
        let i64 = Type::scalar(TypeKind::I64);
        let from = (&self.c.body.instructions)[node.right as usize];
        let base = from.ops[usize::from(from.op == Opcode::Store)];
        let step = node.left;
        let mut load = make_instruction(Opcode::Load, if step == 1 { i64 } else { v128 });
        load.location = from.location;
        let low = self.read_words(load, base, 0)?;
        if step == 1 {
            let low = self.vector(VectorOp::Fromi64, low, Value::none(), -1)?;
            let zero = self.vector(VectorOp::Pzero, Value::none(), Value::none(), -1)?;
            return self.vector(VectorOp::Punpcklbw, low, zero, -1);
        }
        let words = step == 4;
        let mut parts = [low, Value::none()];
        if words {
            parts[1] = self.read_words(load, base, 16)?;
        }
        let shift = if words {
            VectorOp::Psrldi
        } else {
            VectorOp::Psrlwi
        };
        let mask = if node.immediate == 8 * (step - 1) || !(words || clean) {
            Value::none()
        } else {
            self.splat_bits(0xff, words)?
        };
        for part in &mut parts[..if words { 2 } else { 1 }] {
            if node.immediate != 0 {
                *part = self.vector(shift, *part, Value::none(), node.immediate)?;
            }
            if !mask.is(ValueKind::None) {
                *part = self.vector(VectorOp::Pand, *part, mask, -1)?;
            }
        }
        if words {
            return self.vector(VectorOp::Packssdw, parts[0], parts[1], -1);
        }
        Ok(parts[0])
    }

    /// What `load` reads `offset` bytes behind `base`, by a load that another
    /// row was taken from if there is one.
    fn read_words(
        &mut self,
        mut load: Instruction,
        base: Value,
        offset: i64,
    ) -> Result<Value, BadAlloc> {
        let body = self.body();
        let at = locate_steps(body, base);
        let stop = body.instructions[self.tail as usize].next;
        for &id in &self.words {
            let seen = &body.instructions[id as usize];
            let there = locate_steps(body, seen.ops[0]);
            if seen.r#type == load.r#type
                && at.known
                && there.known
                && there.root == at.root
                && there.offset == at.offset.wrapping_add(offset)
                && self.unwritten(seen, seen.next, stop)?
            {
                return Ok(Value::temp(seen.result));
            }
        }
        load.ops[0] = if offset == 0 {
            base
        } else {
            self.beside(base)?
        };
        let out = self.emit(load, load.r#type)?;
        vector::push(&mut self.words, self.tail)?;
        Ok(out)
    }

    /// The address one vector behind `base`.
    fn beside(&mut self, base: Value) -> Result<Value, BadAlloc> {
        let mut next = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        next.ops[0] = base;
        next.ops[1] = integer_value(&mut self.c.body, integer_literal(16))?;
        let pointer = self.c.body.pointer_type();
        self.emit(next, pointer)
    }

    /// A vector of lanes that hold `bits`, of 32 bits each if `words` and of
    /// 16 bits otherwise.
    fn splat_bits(&mut self, bits: i64, words: bool) -> Result<Value, BadAlloc> {
        let bits = integer_value(&mut self.c.body, integer_literal(bits))?;
        let mut lane = self.vector(VectorOp::Fromi32, bits, Value::none(), -1)?;
        if !words {
            lane = self.vector(VectorOp::Pshuflw, lane, Value::none(), 0)?;
        }
        self.vector(VectorOp::Pshufd, lane, Value::none(), 0)
    }

    /// The node for a row of bytes and the type of its lanes. A row that is
    /// cut from values of 16 bits is made as lanes of these. The type is void
    /// for values of different widths.
    fn pixel_row(
        &mut self,
        b: BlockId,
        bytes: &[Value; kMaxLanes],
        stores: &[Stored],
        first: usize,
        last: InstId,
    ) -> Result<(i32, Type), BadAlloc> {
        self.lane_type = Type::scalar(TypeKind::U8);
        let width = |this: &Self, v: Value| {
            (v.is(ValueKind::Temp)).then(|| this.body().temps[v.index as usize].r#type)
        };
        if let Some(r#type) = width(self, bytes[0])
            && lane_bytes(r#type) == 2
        {
            if bytes.iter().any(|v| width(self, *v) != Some(r#type)) {
                return Ok((0, Type::scalar(TypeKind::Void)));
            }
            self.lane_type = r#type;
            return Ok((self.build(b, bytes, stores, first, last, 0)?, r#type));
        }
        if (bytes.iter()).any(|v| width(self, *v).is_some_and(|t| lane_bytes(t) != 1)) {
            return Ok((0, Type::scalar(TypeKind::Void)));
        }
        if let Some(row) = self.byte_row(b, bytes, stores, first, last)? {
            return Ok((row, self.lane_type));
        }
        let cut = |this: &Self, v: Value| {
            let body = this.body();
            let inst = this
                .same_block(b, v)
                .then(|| &body.instructions[body.temps[v.index as usize].def as usize])?;
            (inst.op == Opcode::Convert
                && ConvertOp(inst.sub) == ConvertOp::Trunc
                && lane_bytes(convert_source_type(inst)) == 2)
                .then(|| (inst.ops[0], convert_source_type(inst)))
        };
        if let Some((_, r#type)) = cut(self, bytes[0]) {
            let mut lanes = [Value::none(); kMaxLanes];
            let mut same = true;
            for (lane, &byte) in lanes.iter_mut().zip(bytes) {
                match cut(self, byte) {
                    Some((v, from)) if from == r#type => *lane = v,
                    _ => same = false,
                }
            }
            if same {
                self.lane_type = r#type;
                let row = self.build(b, &lanes, stores, first, last, 0)?;
                if self.vector_cost(row as usize) < kGatherCost {
                    return Ok((row, r#type));
                }
                self.lane_type = Type::scalar(TypeKind::U8);
            }
        }
        Ok((self.add_gather(bytes)?, self.lane_type))
    }

    /// Puts eight neighbouring words together from four rows of bytes: two of
    /// them make the lower halves and two the upper ones, and these are
    /// interleaved.
    pub(super) fn pixels(
        &mut self,
        b: BlockId,
        stores: &[Stored],
        first: usize,
    ) -> Result<bool, BadAlloc> {
        let low = (&self.c.body.instructions)[stores[first].id as usize];
        let mut rows = [[Value::none(); kMaxLanes]; kChannels];
        let mut saved = kPixels as i32 * kPixelCost;
        for (lane, store) in stores[first..first + kPixels].iter().enumerate() {
            let inst = (&self.c.body.instructions)[store.id as usize];
            let Some((bytes, fixed)) = bytes_of_word(&self.c.body, inst.ops[0], low.r#type) else {
                return Ok(false);
            };
            for ((row, byte), fixed) in rows.iter_mut().zip(bytes).zip(fixed.to_le_bytes()) {
                row[lane] = byte;
                if byte.is(ValueKind::None) {
                    let fixed = integer_literal(i64::from(fixed));
                    row[lane] = integer_value(&mut self.c.body, fixed)?;
                    saved -= kFixedByte;
                }
            }
        }
        self.lanes = kPixels as u32;
        self.nodes.clear();
        self.shared = 0;
        let mut last = stores[first].id;
        for store in &stores[first..first + kPixels] {
            if self.position[store.id as usize] > self.position[last as usize] {
                last = store.id;
            }
        }
        if !self.stores_move(stores, first, last)? {
            return Ok(false);
        }
        let mut nodes = [(0i32, self.lane_type); kChannels];
        let mut cost = kWordCost;
        for (node, row) in nodes.iter_mut().zip(&rows) {
            *node = self.pixel_row(b, row, stores, first, last)?;
            if node.1.is_void() {
                return Ok(false);
            }
            cost += self.vector_cost(node.0 as usize);
        }
        if cost >= saved {
            return Ok(false);
        }
        self.block = b;
        self.tail = previous_in_block(&self.c.body, b, last);
        let mut halves = [Value::none(); 2];
        for (k, half) in halves.iter_mut().enumerate() {
            let mut pair = [Value::none(); 2];
            for (side, part) in pair.iter_mut().enumerate() {
                let (index, r#type) = nodes[2 * k + side];
                self.lane_type = r#type;
                let node = self.nodes[index as usize];
                *part = if node.kind == NodeKind::Row {
                    self.make_row(&node, side == 0)?
                } else {
                    self.make(index)?
                };
                // The bits above the byte go, by the shift in an upper half.
                if side == 0
                    && lane_bytes(r#type) == 2
                    && !(node.lanes.iter()).all(|v| fits_byte(&self.c.body, *v))
                {
                    let mask = self.splat_bits(0xff, false)?;
                    *part = self.vector(VectorOp::Pand, *part, mask, -1)?;
                }
            }
            let upper = self.vector(VectorOp::Psllwi, pair[1], Value::none(), 8)?;
            *half = self.vector(VectorOp::Por, pair[0], upper, -1)?;
        }
        let v128 = Type::scalar(TypeKind::V128);
        let mut store = make_instruction(Opcode::Store, v128);
        store.location = low.location;
        store.ops[1] = low.ops[1];
        store.ops[0] = self.vector(VectorOp::Punpcklwd, halves[0], halves[1], -1)?;
        self.emit(store, Type::scalar(TypeKind::Void))?;
        store.ops[1] = self.beside(low.ops[1])?;
        store.ops[0] = self.vector(VectorOp::Punpckhwd, halves[0], halves[1], -1)?;
        self.emit(store, Type::scalar(TypeKind::Void))?;
        self.drop_stores(b, &stores[first..first + kPixels]);
        Ok(true)
    }

    /// Where eight stores of words to one place after the other start in
    /// `stores`, which is sorted by address.
    pub(super) fn word_run(&self, stores: &[Stored], from: usize) -> Option<usize> {
        let r#type = |s: &Stored| self.body().instructions[s.id as usize].r#type;
        (from..(stores.len() + 1).saturating_sub(kPixels)).find(|&first| {
            let run = &stores[first..first + kPixels];
            lane_bytes(r#type(&run[0])) == 4
                && !r#type(&run[0]).is_float()
                && run.iter().enumerate().all(|(lane, s)| {
                    s.at.root == run[0].at.root
                        && s.at.offset == run[0].at.offset.wrapping_add(4 * lane as i64)
                        && r#type(s) == r#type(&run[0])
                })
        })
    }
}
