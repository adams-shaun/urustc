use super::*;
impl LoopVectorizer<'_, '_> {
    /// The type of a word that is all of the copy `inst`, where a load and a
    /// store do the same: the spans of a copy are equal or apart.
    fn copied_word(&self, inst: &Instruction) -> Option<Type> {
        let pointer = |v: Value| {
            v.is(ValueKind::Temp) && self.body().temps[v.index as usize].r#type.is_pointer()
        };
        if inst.op != Opcode::CopyObject
            || inst.flags & IF_VOLATILE.0 != 0
            || !pointer(inst.ops[0])
            || !pointer(inst.ops[1])
        {
            return None;
        }
        match inst.immediate {
            4 => Some(Type::scalar(TypeKind::I32)),
            8 => Some(Type::scalar(TypeKind::I64)),
            _ => None,
        }
    }
    /// Loads and stores the small objects that the loop copies, so that a
    /// vector can hold them. A loop with a copy of another size stays.
    pub(super) fn read_word_copies(&mut self) -> Result<(), BadAlloc> {
        let mut copies = Vec::new();
        let body = self.body();
        let mut prev = kNoId;
        let mut i = body.blocks[self.b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.op == Opcode::CopyObject {
                let Some(word) = self.copied_word(inst) else {
                    return Ok(());
                };
                vector::push(&mut copies, (prev, i, word))?;
            } else if matches!(inst.op, Opcode::Call | Opcode::ZeroInit) {
                return Ok(());
            }
            prev = i;
            i = inst.next;
        }
        for (prev, i, word) in copies {
            let copy = self.body().instructions[i as usize];
            let mut load = make_instruction(Opcode::Load, word);
            load.ops[0] = copy.ops[0];
            load.location = copy.location;
            self.at(self.b, prev);
            let loaded = self.emit(load, word)?;
            let mut store = make_instruction(Opcode::Store, word);
            store.ops[0] = loaded;
            store.ops[1] = copy.ops[1];
            store.location = copy.location;
            store.next = copy.next;
            let p = &mut *self.c.body;
            p.instructions[i as usize] = store;
            vector::resize(&mut self.c.block_of, p.instructions.len(), kNoId)?;
            self.c.block_of[self.tail as usize] = self.b;
        }
        Ok(())
    }
}
