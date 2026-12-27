use super::*;

/// An edge out of a loop on which one counter has a known value.
#[derive(Clone, Copy)]
struct CountedExit {
    from: BlockId,
    to: BlockId,
    counter: usize,
    /// The test reads the counter after its step.
    stepped: bool,
    /// None stands for zero, where the branch reads the counter itself.
    bound: Value,
    /// The loop goes on while the counter is on this side of the bound. The
    /// first test may find it past the bound.
    stays: Option<ComparePredicate>,
    /// Where the values go, once there are any.
    at: Option<(BlockId, InstId)>,
}

/// A counter named outside its loop.
#[derive(Clone, Copy)]
struct OutsideRead {
    inst: InstId,
    /// The operand of a phi, or none for an instruction that reads the counter
    /// in place.
    operand: u32,
    /// The block of the instruction, or that from which the phi is entered.
    block: BlockId,
    counter: usize,
    stepped: bool,
}

struct LoopCounter {
    owner: u32,
    iv: Induction,
}

impl LoopPass<'_, '_> {
    /// Computes what counters are after their loop from what they were before.
    ///
    /// The variable of a loop and that of the code around it are often one:
    /// the position in a buffer, say, which several loops move on. In SSA form
    /// phis join them, and an engine for WebAssembly gives all values that
    /// phis join one place if it can. In a large function that place is in
    /// memory, in the shortest loop too. A counter that ends with its loop has
    /// a place of its own.
    pub(super) fn end_counters(&mut self) -> Result<bool, BadAlloc> {
        self.c.ensure_cfg()?;
        find_loops(&self.c.body, &self.c.cfg, &mut self.forest)?;
        if self.forest.loops.is_empty() {
            return Ok(false);
        }
        self.c.entry_block_of(Some(&END_COUNTERS), true)?;
        let counters = self.loop_counters()?;
        if counters.is_empty() {
            return Ok(false);
        }
        let reads = self.outside_reads(&counters)?;
        let mut changed = false;
        let mut first = 0;
        while first < counters.len() {
            let owner = counters[first].owner;
            let mut last = first;
            while last < counters.len() && counters[last].owner == owner {
                last += 1;
            }
            let read = |r: &&OutsideRead| (first..last).contains(&r.counter);
            if reads.iter().any(|r| read(&r) && r.operand != kNoId) {
                let mut exits = self.counted_exits(owner, &counters, first..last)?;
                for counter in first..last {
                    changed |= self.end_counter(&counters, counter, &reads, &mut exits)?;
                }
            }
            first = last;
        }
        if changed {
            self.c.invalidate_block_of();
            self.c.invalidate_uses();
        }
        Ok(changed)
    }

    fn loop_counters(&self) -> Result<Vec<LoopCounter>, BadAlloc> {
        let body = self.body();
        let mut counters = Vec::new();
        for owner in 0..self.forest.loops.len() as u32 {
            let l = &self.forest.loops[owner as usize];
            if l.latches.len() != 1 {
                continue;
            }
            let mut i = r!(body, blocks, l.header).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                let mut iv = Induction::default();
                if self.induction(owner, i, &mut iv, false) {
                    vector::push(&mut counters, LoopCounter { owner, iv })?;
                }
                i = r!(body, instructions, i).next;
            }
        }
        Ok(counters)
    }

    fn outside_reads(&self, counters: &[LoopCounter]) -> Result<Vec<OutsideRead>, BadAlloc> {
        let body = self.body();
        let mut named = Vec::new();
        vector::assign(&mut named, body.temps.len(), kNoId)?;
        for (k, counter) in counters.iter().enumerate() {
            named[counter.iv.value as usize] = 2 * k as u32;
            named[counter.iv.next as usize] = 2 * k as u32 + 1;
        }
        let mut reads = Vec::new();
        for &b in &body.layout {
            let mut i = r!(body, blocks, b).first;
            while i != kNoId {
                let inst = &r!(body, instructions, i);
                let phi = inst.op == Opcode::Phi;
                let mut read = |v: Value, operand: u32, block: BlockId| {
                    let name = if v.is(ValueKind::Temp) {
                        named[v.index as usize]
                    } else {
                        kNoId
                    };
                    if name == kNoId || in_loop(&self.forest, counters[name as usize / 2].owner, b)
                    {
                        return Ok(());
                    }
                    let read = OutsideRead {
                        inst: i,
                        operand,
                        block,
                        counter: name as usize / 2,
                        stepped: name % 2 != 0,
                    };
                    vector::push(&mut reads, read)
                };
                if phi {
                    for k in (0..inst.extra_count).step_by(2) {
                        let k = inst.extra_first + k;
                        read(
                            r!(body, operands, k + 1),
                            k + 1,
                            r!(body, operands, k).index,
                        )?;
                    }
                } else {
                    for_each_operand_const(body, inst, |v| read(*v, kNoId, b))?;
                }
                i = inst.next;
            }
        }
        Ok(reads)
    }

    fn counted_exits(
        &self,
        owner: u32,
        counters: &[LoopCounter],
        own: std::ops::Range<usize>,
    ) -> Result<Vec<CountedExit>, BadAlloc> {
        let cfg = &self.c.cfg;
        let mut exits = Vec::new();
        for &from in &self.forest.loops[owner as usize].blocks {
            for k in r!(cfg, succ_first, from)..r!(cfg, succ_first, from + 1) {
                let to = r!(cfg, succs, k);
                if in_loop(&self.forest, owner, to) || r!(cfg, flags, to) & BF_HANDLER != 0 {
                    continue;
                }
                for counter in own.clone() {
                    if let Some(exit) = self.counted_exit(owner, from, to, &counters[counter].iv) {
                        vector::push(&mut exits, CountedExit { counter, ..exit })?;
                        break;
                    }
                }
            }
        }
        Ok(exits)
    }

    /// The value that the test at the end of `from` gives `iv` on the way to `to`.
    fn counted_exit(
        &self,
        owner: u32,
        from: BlockId,
        to: BlockId,
        iv: &Induction,
    ) -> Option<CountedExit> {
        let body = self.body();
        let term = &r!(body, instructions, r!(body, blocks, from).last);
        if term.op != Opcode::Branch
            || !term.ops[0].is(ValueKind::Temp)
            || term.ops[1].index == term.ops[2].index
        {
            return None;
        }
        let taken = term.ops[1].index == to;
        let named = |v: Value| v.is(ValueKind::Temp) && (v.index == iv.value || v.index == iv.next);
        if named(term.ops[0]) {
            return (!taken).then_some(CountedExit {
                from,
                to,
                counter: 0,
                stepped: term.ops[0].index == iv.next,
                bound: Value::none(),
                stays: None,
                at: None,
            });
        }
        let def = r!(body, temps, term.ops[0].index).def;
        if def == kNoId || r!(body, instructions, def).op != Opcode::Compare {
            return None;
        }
        let test = &r!(body, instructions, def);
        let side = (0..2).find(|&side| named(test.ops[side]))?;
        let bound = test.ops[1 - side];
        if !self.invariant(owner, bound) {
            return None;
        }
        let mut leaves = ComparePredicate(test.sub);
        if side == 1 {
            leaves = swapped(leaves);
        }
        if !taken {
            leaves = inverted(leaves);
        }
        let stepped = test.ops[side].index == iv.next;
        let exit = CountedExit {
            from,
            to,
            counter: 0,
            stepped,
            bound,
            stays: None,
            at: None,
        };
        if leaves == ComparePredicate::Eq {
            return Some(exit);
        }
        let stays = inverted(leaves);
        let towards = match iv.step_bytes {
            1 => stays == ComparePredicate::Lt || stays == ComparePredicate::Ult,
            -1 => stays == ComparePredicate::Gt || stays == ComparePredicate::Ugt,
            _ => false,
        };
        // The counter reaches the bound itself only if each pass tests it.
        let latch = self.forest.loops[owner as usize].latches[0];
        (towards && !iv.pointer && self.c.cfg.dominates(from, latch)).then_some(CountedExit {
            stays: Some(stays),
            ..exit
        })
    }

    /// The exit through which control got to `read`, if there is only one.
    fn exit_before(&self, read: &OutsideRead, exits: &[CountedExit]) -> Option<usize> {
        let cfg = &self.c.cfg;
        exits.iter().position(|exit| {
            (read.operand != kNoId
                && read.block == exit.from
                && self.c.block_of[read.inst as usize] == exit.to)
                || (one_way_to(cfg, exit.to) && cfg.dominates(exit.to, read.block))
        })
    }

    fn end_counter(
        &mut self,
        counters: &[LoopCounter],
        counter: usize,
        reads: &[OutsideRead],
        exits: &mut [CountedExit],
    ) -> Result<bool, BadAlloc> {
        let iv = counters[counter].iv;
        let own = |r: &&OutsideRead| r.counter == counter;
        let mut joined = false;
        for read in reads.iter().filter(own) {
            if read.operand == kNoId {
                continue;
            }
            let known = self
                .exit_before(read, exits)
                .is_some_and(|x| self.final_value_known(counters, &iv, &exits[x]));
            if !known {
                return Ok(false);
            }
            joined = true;
        }
        if !joined {
            return Ok(false);
        }
        let mut values = Vec::new();
        vector::assign(&mut values, 2 * exits.len(), Value::none())?;
        for read in reads.iter().filter(own) {
            let Some(x) = self.exit_before(read, exits) else {
                continue;
            };
            if !self.final_value_known(counters, &iv, &exits[x]) {
                continue;
            }
            let slot = 2 * x + usize::from(read.stepped);
            if values[slot].is(ValueKind::None) {
                values[slot] = self.final_value(counters, &iv, &mut exits[x], read.stepped)?;
            }
            let value = values[slot];
            let body = self.body_mut();
            if read.operand != kNoId {
                body.operands[read.operand as usize] = value;
                continue;
            }
            let name = if read.stepped { iv.next } else { iv.value };
            for_each_operand_mut(
                &mut body.operands,
                &mut body.instructions[read.inst as usize],
                |v| {
                    if v.is(ValueKind::Temp) && v.index == name {
                        *v = value;
                    }
                    Ok::<_, BadAlloc>(())
                },
            )?;
        }
        Ok(true)
    }

    fn final_value_known(
        &self,
        counters: &[LoopCounter],
        iv: &Induction,
        exit: &CountedExit,
    ) -> bool {
        let body = self.body();
        let tested = &counters[exit.counter].iv;
        let bits = |iv: &Induction| integer_bits(r!(body, temps, iv.value).r#type.kind());
        !iv.pointer
            && !tested.pointer
            && bits(tested) >= bits(iv)
            && matches!(bits(iv), 32 | 64)
            && (iv.step_bytes == tested.step_bytes
                || iv.step_bytes == tested.step_bytes.wrapping_neg())
    }

    fn final_value(
        &mut self,
        counters: &[LoopCounter],
        iv: &Induction,
        exit: &mut CountedExit,
        stepped: bool,
    ) -> Result<Value, BadAlloc> {
        let tested = counters[exit.counter].iv;
        let latch = self.forest.loops[counters[exit.counter].owner as usize].latches[0];
        let body = &mut *self.c.body;
        // Another loop's counter may have been there, which ended.
        let start = |iv: &Induction, body: &FunctionBody| {
            let phi = &body.instructions[iv.phi as usize];
            let first = phi.extra_first as usize;
            let entered = usize::from(body.operands[first].index == latch);
            body.operands[first + 2 * entered + 1]
        };
        let (init, tested_init) = (start(iv, body), start(&tested, body));
        let (block, mut at) = match exit.at {
            Some(place) => place,
            None => exit_place(body, &self.c.cfg, exit)?,
        };
        let mut emit = |mut inst: Instruction,
                        body: &mut FunctionBody|
         -> Result<Value, BadAlloc> {
            inst.location = body.instructions[body.blocks[block as usize].last as usize].location;
            let id = append_instruction(body, inst)?;
            let ty = if inst.op == Opcode::Compare {
                Type::scalar(TypeKind::I64)
            } else {
                inst.r#type
            };
            let result = append_temp(body, ty, id)?;
            body.instructions[id as usize].result = result;
            insert_after(body, block, at, id);
            at = id;
            Ok(Value::temp(result))
        };
        let binary = |op: BinaryOp, ty: Type, a: Value, b: Value| {
            let mut inst = make_instruction(Opcode::Binary, ty);
            inst.sub = op.0;
            inst.ops[0] = a;
            inst.ops[1] = b;
            inst
        };
        let from = body.temps[tested.value as usize].r#type;
        let ty = body.temps[iv.value as usize].r#type;
        let mut end = exit.bound;
        if end.is(ValueKind::None) {
            end = counter_literal(body, from, 0)?;
        }
        if let Some(stays) = exit.stays {
            let mut tested_first = tested_init;
            if exit.stepped {
                let step = counter_literal(body, from, tested.step_bytes)?;
                tested_first = emit(binary(BinaryOp::Add, from, tested_init, step), body)?;
            }
            let mut entered = make_instruction(Opcode::Compare, from);
            entered.sub = stays.0;
            entered.ops[0] = tested_first;
            entered.ops[1] = exit.bound;
            let entered = emit(entered, body)?;
            let mut choose = make_instruction(Opcode::Select, from);
            choose.ops = [entered, exit.bound, tested_first];
            end = emit(choose, body)?;
        }
        let mut value = end;
        if iv.value != tested.value {
            // The counters move together or in opposite directions.
            let same = iv.step_bytes == tested.step_bytes;
            let zero = end.is(ValueKind::Integer) && body.literals[end.index as usize].low == 0;
            let mut moved = if zero {
                tested_init
            } else if same {
                emit(binary(BinaryOp::Sub, from, end, tested_init), body)?
            } else {
                emit(binary(BinaryOp::Sub, from, tested_init, end), body)?
            };
            if from.kind() != ty.kind() {
                let narrow = integer_bits(from.kind()) > integer_bits(ty.kind());
                let mut convert = make_instruction(
                    if narrow {
                        Opcode::Convert
                    } else {
                        Opcode::Copy
                    },
                    ty,
                );
                convert.ops[0] = moved;
                if narrow {
                    convert.sub = ConvertOp::Trunc.0;
                    set_convert_source_type(&mut convert, from);
                }
                moved = emit(convert, body)?;
            }
            let back = zero && same;
            let op = if back { BinaryOp::Sub } else { BinaryOp::Add };
            value = emit(binary(op, ty, init, moved), body)?;
        }
        if stepped != exit.stepped {
            let step = if stepped {
                iv.step_bytes
            } else {
                iv.step_bytes.wrapping_neg()
            };
            let step = counter_literal(body, ty, step)?;
            value = emit(binary(BinaryOp::Add, ty, value, step), body)?;
        }
        exit.at = Some((block, at));
        Ok(value)
    }
}

fn counter_literal(body: &mut FunctionBody, ty: Type, value: i64) -> Result<Value, BadAlloc> {
    integer_value(body, normalize_integer(ty, integer_literal(value)))
}

fn one_way_to(cfg: &Cfg, block: BlockId) -> bool {
    r!(cfg, pred_first, block + 1) - r!(cfg, pred_first, block) == 1
}

/// The start of the exit's block, or of a new block on the way if that has phis
/// or other ways in.
fn exit_place(
    body: &mut FunctionBody,
    cfg: &Cfg,
    exit: &CountedExit,
) -> Result<(BlockId, InstId), BadAlloc> {
    let first = body.blocks[exit.to as usize].first;
    if one_way_to(cfg, exit.to) && body.instructions[first as usize].op != Opcode::Phi {
        return Ok((exit.to, kNoId));
    }
    let block = append_block(body, BlockKind::Split)?;
    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
    jump.ops[0] = Value::block(exit.to);
    let last = body.blocks[exit.from as usize].last;
    jump.location = body.instructions[last as usize].location;
    let id = append_instruction(body, jump)?;
    insert_after(body, block, kNoId, id);
    redirect_successors(body, last, exit.to, block);
    rename_phi_incoming(body, exit.to, exit.from, block);
    let place = body.layout.iter().position(|&b| b == exit.to);
    vector::push(&mut body.layout, block)?;
    if let Some(place) = place {
        body.layout[place..].rotate_right(1);
    }
    Ok((block, kNoId))
}
