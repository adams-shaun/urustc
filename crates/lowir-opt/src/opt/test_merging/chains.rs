//! Runs of one value that a chain of branches with a common target tests.
use super::*;

fn analyze_run_chain(runs: &[Test], allow_64: bool) -> Option<ChainPlan> {
    if runs.len() < 2 {
        return None;
    }
    let all = runs[0].all;
    let mut intervals = [(0u64, 0u64); kChainBlocks * 2];
    let mut count = 0usize;
    for t in runs {
        if t.span >= all {
            return None;
        }
        if t.low <= all - t.span {
            intervals[count] = (t.low, t.low + t.span);
            count += 1;
        } else {
            intervals[count] = (t.low, all);
            count += 1;
            intervals[count] = (0, t.low.wrapping_add(t.span) & all);
            count += 1;
        }
    }
    intervals[..count].sort_unstable_by_key(|&(lo, _)| lo);
    let mut merged = [(0u64, 0u64); kChainBlocks * 2];
    let mut m = 0usize;
    for &(lo, hi) in &intervals[..count] {
        if m > 0 && (merged[m - 1].1 == u64::MAX || lo <= merged[m - 1].1 + 1) {
            merged[m - 1].1 = merged[m - 1].1.max(hi);
        } else {
            merged[m] = (lo, hi);
            m += 1;
        }
    }
    if m == 0 || (m == 1 && merged[0].0 == 0 && merged[0].1 == all) {
        return None;
    }
    if m == 1 {
        let mut single = runs[0];
        single.kind = TestKind::Run;
        single.low = merged[0].0;
        single.span = merged[0].1 - merged[0].0;
        return Some(ChainPlan::SingleRun(single));
    }
    if m == 2 && merged[0].0 == 0 && merged[1].1 == all {
        let low = merged[1].0;
        let span = (all - low) + 1 + merged[0].1;
        if span < all {
            let mut single = runs[0];
            single.kind = TestKind::Run;
            single.low = low;
            single.span = span;
            return Some(ChainPlan::SingleRun(single));
        }
        return None;
    }
    let min_v = merged[0].0;
    let max_v = merged[m - 1].1;
    let range = max_v - min_v;
    if runs.len() == 2 && !(allow_64 && range < 32 && (runs[0].span > 0 || runs[1].span > 0)) {
        return None;
    }
    let (mask_ty, base, span) = if max_v < 32 {
        (Type::scalar(TypeKind::U32), 0, max_v)
    } else if range < 32 {
        (Type::scalar(TypeKind::U32), min_v, range)
    } else if allow_64 && max_v < 64 {
        (Type::scalar(TypeKind::I64), 0, max_v)
    } else if allow_64 && range < 64 {
        (Type::scalar(TypeKind::I64), min_v, range)
    } else {
        return None;
    };
    let mut mask = 0u64;
    for &(lo, hi) in &merged[..m] {
        for v in lo..=hi {
            mask |= 1u64 << (v - base);
        }
    }
    if mask == 0 {
        return None;
    }
    Some(ChainPlan::BitMask {
        mask_ty,
        base,
        span,
        mask,
    })
}

impl TestMerging<'_, '_> {
    pub(super) fn merge_run_chain(
        &mut self,
        head: (BlockId, InstId, Instruction),
        pair: (Test, Test),
        targets: (BlockId, BlockId, BlockId),
    ) -> Result<bool, BadAlloc> {
        let (e, _, _) = head;
        let (first, second) = pair;
        let (next, shared, rest) = targets;
        if !self.chains
            || first.kind != TestKind::Run
            || second.kind != TestKind::Run
            || first.value != second.value
            || first.r#type != second.r#type
        {
            return Ok(false);
        }
        let mut blocks = [kNoId; kChainBlocks];
        let mut runs = [Test::default(); kChainBlocks];
        let mut tails = [kNoId; kChainBlocks];
        blocks[0] = e;
        runs[0] = first;
        tails[0] = next;
        blocks[1] = next;
        runs[1] = second;
        tails[1] = rest;
        let mut n = 2usize;
        let mut cur = rest;
        let mut keep_last = false;
        let mut last_jump_target = kNoId;
        while n < kChainBlocks {
            if cur == e || cur == shared || blocks[..n].contains(&cur) {
                break;
            }
            let plain = self.second_block(cur, blocks[n - 1]);
            if !plain {
                let cfg = &self.c.context().cfg;
                let body = self.body();
                if self.touched[cur as usize] != 0
                    || (cfg.flags[cur as usize] & (BF_HANDLER | BF_EH)) != 0
                    || cfg.pred_count(cur) != 1
                    || cfg.pred.targets()[cfg.pred.offsets()[cur as usize] as usize]
                        != blocks[n - 1]
                {
                    break;
                }
                let last = body.blocks[cur as usize].last;
                if last == kNoId || body.instructions[last as usize].op != Opcode::Branch {
                    break;
                }
                let mut pure_ok = true;
                let mut ii = body.blocks[cur as usize].first;
                while ii != kNoId && ii != last {
                    let inst = body.instructions[ii as usize];
                    if inst.op == Opcode::Phi || !is_pure(&inst) || inst.flags & IF_VOLATILE.0 != 0
                    {
                        pure_ok = false;
                        break;
                    }
                    ii = inst.next;
                }
                if !pure_ok {
                    break;
                }
            }
            let inner = self.body().instructions[self.body().blocks[cur as usize].last as usize];
            if plain && !self.dies(inner.ops[0]) {
                break;
            }
            let inner_true = inner.ops[1].index;
            let inner_false = inner.ops[2].index;
            if (inner_true != shared) == (inner_false != shared)
                || inner_true == cur
                || inner_false == cur
            {
                break;
            }
            let next_tail = if inner_true == shared {
                inner_false
            } else {
                inner_true
            };
            if plain
                && (next_tail == e
                    || next_tail == shared
                    || blocks[..n].contains(&next_tail)
                    || self.touched[next_tail as usize] != 0
                    || (self.c.context().cfg.flags[next_tail as usize] & BF_HANDLER) != 0)
            {
                break;
            }
            if !same_inputs(self.body(), shared, e, cur) {
                break;
            }
            let mut t_cur = Test::default();
            if !self.test_of(inner.ops[0], true, &mut t_cur) {
                break;
            }
            if inner_true != shared {
                t_cur = complement(t_cur);
            }
            if t_cur.kind != TestKind::Run
                || t_cur.value != first.value
                || t_cur.r#type != first.r#type
            {
                break;
            }
            blocks[n] = cur;
            runs[n] = t_cur;
            if !plain {
                tails[n] = cur;
                keep_last = true;
                last_jump_target = next_tail;
                n += 1;
                break;
            }
            tails[n] = next_tail;
            cur = next_tail;
            n += 1;
        }
        if n < 2 {
            return Ok(false);
        }
        let allow_64 = !is_i386(self.c.context().program().target);
        let mut chosen: Option<(usize, ChainPlan)> = None;
        for k in (2..=n).rev() {
            if let Some(plan) = analyze_run_chain(&runs[..k], allow_64) {
                chosen = Some((k, plan));
                break;
            }
        }
        let Some((k, plan)) = chosen else {
            // The chain after the first test may still become one mask.
            let twin = (1..n).find(|&j| super::boolean::matching_bit(&first, &runs[j]).is_some());
            let Some(j) = twin.filter(|&j| {
                (j.max(2)..n).all(|k| analyze_run_chain(&runs[1..=k], allow_64).is_none())
            }) else {
                return Ok(false);
            };
            let after = if keep_last && j == n - 1 {
                last_jump_target
            } else {
                tails[j]
            };
            self.test_twins(head, (first, runs[j]), (next, shared), (blocks[j], after))?;
            return Ok(true);
        };
        self.emit_run_chain(
            head,
            first,
            &blocks[..k],
            (shared, tails[k - 1]),
            (keep_last && k == n).then_some(last_jump_target),
            plan,
        )
    }
    /// Tests for both runs of `pair`, which differ in one bit, where the first
    /// one is tested. The block `twin` of the second test goes on to `after`.
    fn test_twins(
        &mut self,
        (e, term, branch): (BlockId, InstId, Instruction),
        pair: (Test, Test),
        (next, shared): (BlockId, BlockId),
        (twin, after): (BlockId, BlockId),
    ) -> Result<(), BadAlloc> {
        let mut at = previous_in_block(self.body(), e, term);
        let both = self.without_bit(e, &mut at, pair, branch.location)?;
        let test = self.emit(e, &mut at, &both, branch.location)?;
        let condition = self.add(e, &mut at, test, Type::scalar(TypeKind::I64))?;
        let body = self.body_mut();
        let out = &mut body.instructions[term as usize];
        out.ops = [condition, Value::block(shared), Value::block(next)];
        out.sub = BranchPrediction::None.0;
        remove_phi_incoming(body, shared, twin);
        let last = body.blocks[twin as usize].last;
        let end = &mut body.instructions[last as usize];
        end.op = Opcode::Jump;
        end.sub = 0;
        end.ops = [Value::block(after), Value::none(), Value::none()];
        for b in [e, twin, shared, after] {
            self.touched[b as usize] = 1;
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            let stats = self.c.stats_mut();
            stats.branches_folded = stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats_mut().branches_folded.pre_increment();
        }
        Ok(())
    }
    fn emit_run_chain(
        &mut self,
        head: (BlockId, InstId, Instruction),
        first: Test,
        blocks: &[BlockId],
        exits: (BlockId, BlockId),
        kept_jump: Option<BlockId>,
        plan: ChainPlan,
    ) -> Result<bool, BadAlloc> {
        let (e, term, branch) = head;
        let k = blocks.len();
        let (shared, tail) = exits;
        let dead_end = k - usize::from(kept_jump.is_some());
        match plan {
            ChainPlan::SingleRun(mut single) => {
                let other = shorter(&mut single);
                let mut at = previous_in_block(self.body(), e, term);
                let test = self.emit(e, &mut at, &single, branch.location)?;
                let condition = self.add(e, &mut at, test, Type::scalar(TypeKind::I64))?;
                let body = self.body_mut();
                let out = &mut body.instructions[term as usize];
                out.ops[0] = condition;
                out.ops[1] = Value::block(if other { tail } else { shared });
                out.ops[2] = Value::block(if other { shared } else { tail });
                out.sub = BranchPrediction::None.0;
                for &b in &blocks[1..k] {
                    remove_phi_incoming(body, shared, b);
                }
                if let Some(last_jump_target) = kept_jump {
                    let last = body.blocks[tail as usize].last;
                    let end = &mut body.instructions[last as usize];
                    end.op = Opcode::Jump;
                    end.sub = 0;
                    end.ops = [Value::block(last_jump_target), Value::none(), Value::none()];
                } else {
                    rename_phi_incoming(body, tail, blocks[k - 1], e);
                }
                for &b in &blocks[1..dead_end] {
                    let last = body.blocks[b as usize].last;
                    let end = &mut body.instructions[last as usize];
                    end.op = Opcode::Unreachable;
                    end.ops = [Value::none(); 3];
                }
                for &b in &blocks[..k] {
                    self.touched[b as usize] = 1;
                }
                self.touched[shared as usize] = 1;
                self.touched[tail as usize] = 1;
                #[cfg(not(feature = "telemetry-off"))]
                {
                    let stats = self.c.stats_mut();
                    stats.branches_folded = stats.branches_folded.wrapping_add((k - 1) as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    for _ in 1..k {
                        self.c.stats_mut().branches_folded.pre_increment();
                    }
                }
                Ok(true)
            }
            ChainPlan::BitMask {
                mask_ty,
                base,
                span,
                mask,
            } => {
                let b1 = blocks[1];
                let orig_ty = first.r#type;
                let mut at = previous_in_block(self.body(), e, term);
                let off = if base == 0 {
                    first.value
                } else {
                    let mut sub = make_instruction(Opcode::Binary, orig_ty);
                    sub.sub = BinaryOp::Sub.0;
                    sub.location = branch.location;
                    sub.ops[0] = first.value;
                    sub.ops[1] = integer_value(
                        self.body_mut(),
                        normalize_integer(orig_ty, Literal { low: base, high: 0 }),
                    )?;
                    self.add(e, &mut at, sub, orig_ty)?
                };
                let mut guard_cmp = make_instruction(Opcode::Compare, orig_ty);
                guard_cmp.sub = ComparePredicate::Ule.0;
                guard_cmp.location = branch.location;
                guard_cmp.ops[0] = off;
                guard_cmp.ops[1] = integer_value(
                    self.body_mut(),
                    normalize_integer(orig_ty, Literal { low: span, high: 0 }),
                )?;
                let guard = self.add(e, &mut at, guard_cmp, Type::scalar(TypeKind::I64))?;
                {
                    let out = &mut self.body_mut().instructions[term as usize];
                    out.ops[0] = guard;
                    out.ops[1] = Value::block(b1);
                    out.ops[2] = Value::block(tail);
                    out.sub = BranchPrediction::None.0;
                }

                let b1_term = self.body().blocks[b1 as usize].last;
                let b1_loc = self.body().instructions[b1_term as usize].location;
                self.body_mut().blocks[b1 as usize].first = b1_term;
                let mut b1_at = kNoId;
                let orig_bytes = storage_bytes(orig_ty);
                let mask_bytes = storage_bytes(mask_ty);
                let idx = if orig_ty == mask_ty {
                    off
                } else if orig_bytes == mask_bytes {
                    let mut cp = make_instruction(Opcode::Copy, mask_ty);
                    cp.location = b1_loc;
                    cp.ops[0] = off;
                    self.add(b1, &mut b1_at, cp, mask_ty)?
                } else {
                    let mut cv = make_instruction(Opcode::Convert, mask_ty);
                    cv.sub = if orig_bytes < mask_bytes {
                        ConvertOp::ZExt.0
                    } else {
                        ConvertOp::Trunc.0
                    };
                    cv.location = b1_loc;
                    cv.ops[0] = off;
                    set_convert_source_type(&mut cv, orig_ty);
                    self.add(b1, &mut b1_at, cv, mask_ty)?
                };
                let mut shl = make_instruction(Opcode::Binary, mask_ty);
                shl.sub = BinaryOp::Shl.0;
                shl.location = b1_loc;
                shl.ops[0] = integer_value(
                    self.body_mut(),
                    normalize_integer(mask_ty, Literal { low: 1, high: 0 }),
                )?;
                shl.ops[1] = idx;
                let bit = self.add(b1, &mut b1_at, shl, mask_ty)?;
                let mut and = make_instruction(Opcode::Binary, mask_ty);
                and.sub = BinaryOp::And.0;
                and.location = b1_loc;
                and.ops[0] = bit;
                and.ops[1] = integer_value(
                    self.body_mut(),
                    normalize_integer(mask_ty, Literal { low: mask, high: 0 }),
                )?;
                let hit = self.add(b1, &mut b1_at, and, mask_ty)?;
                {
                    let b1_out = &mut self.body_mut().instructions[b1_term as usize];
                    b1_out.ops[0] = hit;
                    b1_out.ops[1] = Value::block(shared);
                    b1_out.ops[2] = Value::block(tail);
                    b1_out.sub = BranchPrediction::None.0;
                }
                let body = self.body_mut();
                remove_phi_incoming(body, shared, e);
                for &b in &blocks[2..k] {
                    remove_phi_incoming(body, shared, b);
                }
                if let Some(last_jump_target) = kept_jump {
                    let last = body.blocks[tail as usize].last;
                    let end = &mut body.instructions[last as usize];
                    end.op = Opcode::Jump;
                    end.sub = 0;
                    end.ops = [Value::block(last_jump_target), Value::none(), Value::none()];
                } else {
                    duplicate_phi_incoming(body, tail, blocks[k - 1], e, b1)?;
                }
                for &b in &blocks[2..dead_end] {
                    let last = body.blocks[b as usize].last;
                    let end = &mut body.instructions[last as usize];
                    end.op = Opcode::Unreachable;
                    end.ops = [Value::none(); 3];
                }
                for &b in &blocks[..k] {
                    self.touched[b as usize] = 1;
                }
                self.touched[shared as usize] = 1;
                self.touched[tail as usize] = 1;
                #[cfg(not(feature = "telemetry-off"))]
                {
                    let stats = self.c.stats_mut();
                    stats.branches_folded = stats.branches_folded.wrapping_add((k - 2) as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    for _ in 2..k {
                        self.c.stats_mut().branches_folded.pre_increment();
                    }
                }
                Ok(true)
            }
        }
    }
}
