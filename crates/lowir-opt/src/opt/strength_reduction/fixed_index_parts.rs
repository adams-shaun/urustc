//! Indexes with a part that no round of the loop changes.
//!
//! `base[fixed + i]` takes an addition in each round. With `base + fixed` made
//! before the loop, the counter alone is the index. In `base[fixed - i]` the
//! index is a second counter, which goes down.

use super::super::function_ir_h::*;
use super::super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::super::lowir_instruction_h::*;
use super::super::lowir_types_h::*;
use super::super::target_model_h::{is_aarch64, is_wasm};
use super::{Scaled, StrengthReduction};
use crate::compat::{BadAlloc, vector};

const kFixedTerms: usize = 3;
const kIndexLinks: usize = 6;
const kMovedPointers: usize = 6;
const kIndexSites: usize = 64;

/// A term of an index and whether it is subtracted.
type FixedTerm = (Value, bool);

/// `fixed + counter + offset`, or `fixed - counter + offset`.
#[derive(Clone, Copy)]
struct Parts {
    counter: usize,
    down: bool,
    fixed: [FixedTerm; kFixedTerms],
    offset: i64,
}

/// An index to rewrite: `sum` elements of type `r#type` from its base.
#[derive(Clone, Copy)]
struct Site {
    id: InstId,
    parts: Parts,
    r#type: Type,
    sum: TempId,
    /// The bytes of the sum, if the index counts bytes.
    product: TempId,
}

/// A base with its fixed part added, before the loop.
struct Moved {
    r#type: Type,
    base: Value,
    fixed: [FixedTerm; kFixedTerms],
    pointer: Value,
}

impl StrengthReduction<'_, '_> {
    fn literal_of(&self, v: Value) -> Option<i64> {
        v.is(ValueKind::Integer)
            .then(|| self.c.body.literals[v.index as usize].low as i64)
    }

    /// The addition or subtraction in the loop that makes the 64-bit `v`.
    fn sum_in_loop(&self, loop_id: u32, v: Value) -> Option<&Instruction> {
        let body = &*self.c.body;
        if !v.is(ValueKind::Temp) || self.outside(loop_id, v) {
            return None;
        }
        let inst = body
            .instructions
            .get(body.temps[v.index as usize].def as usize)?;
        (inst.op == Opcode::Binary
            && matches!(BinaryOp(inst.sub), BinaryOp::Add | BinaryOp::Sub)
            && inst.r#type.kind() == TypeKind::I64)
            .then_some(inst)
    }

    /// What the index `inst` counts: elements of a type, where a product with
    /// their size may make bytes of them. The product is the third.
    fn counted(&self, loop_id: u32, inst: &Instruction) -> Option<(Value, Type, TempId)> {
        if inst.op != Opcode::Index
            || !inst.ops[1].is(ValueKind::Temp)
            || !self.outside(loop_id, inst.ops[0])
        {
            return None;
        }
        let body = &*self.c.body;
        let index = inst.ops[1];
        let direct = Some((index, inst.r#type, kNoId));
        if storage_bytes(inst.r#type) != 1 || self.outside(loop_id, index) {
            return direct;
        }
        let made = body
            .instructions
            .get(body.temps[index.index as usize].def as usize)?;
        if made.op != Opcode::Binary
            || made.sub != BinaryOp::Mul.0
            || made.r#type.kind() != TypeKind::I64
        {
            return direct;
        }
        let kind = match self.literal_of(made.ops[1])? {
            2 => TypeKind::I16,
            4 => TypeKind::I32,
            8 => TypeKind::I64,
            _ => return None,
        };
        Some((made.ops[0], Type::scalar(kind), index.index))
    }

    fn parts_of(&self, loop_id: u32, index: Value) -> Option<Parts> {
        let mut parts = Parts {
            counter: 0,
            down: false,
            fixed: [(Value::none(), false); kFixedTerms],
            offset: 0,
        };
        let mut terms = 0;
        let mut value = index;
        for _ in 0..kIndexLinks {
            if let Some(k) = self
                .counters
                .iter()
                .position(|c| value.is(ValueKind::Temp) && c.phi == value.index)
            {
                parts.counter = k;
                return (terms > 0 || parts.down).then_some(parts);
            }
            let sum = self.sum_in_loop(loop_id, value)?;
            let subtract = sum.sub == BinaryOp::Sub.0;
            let side = usize::from(!self.outside(loop_id, sum.ops[1]));
            let term = sum.ops[1 - side];
            if !self.outside(loop_id, term) {
                return None;
            }
            // Which of the two the subtraction takes away.
            let negative = parts.down != (subtract && side == 0);
            parts.down ^= subtract && side == 1;
            if let Some(n) = self.literal_of(term) {
                let n = if negative { n.wrapping_neg() } else { n };
                parts.offset = parts.offset.checked_add(n)?;
            } else {
                *parts.fixed.get_mut(terms)? = (term, negative);
                terms += 1;
            }
            value = sum.ops[side];
        }
        None
    }

    /// Whether an index in block `b` can count on being read in each round.
    fn in_each_round(&self, loop_id: u32, b: BlockId) -> bool {
        self.forest.loops[loop_id as usize]
            .latches
            .iter()
            .all(|&latch| self.c.cfg.dominates(b, latch))
    }

    /// Whether the loop at `loop_id` has an index with a sum, which wants a
    /// place before the loop.
    pub(super) fn indexes_a_sum(&self, loop_id: u32) -> bool {
        let body = &*self.c.body;
        let l = &self.forest.loops[loop_id as usize];
        let innermost = |&b: &BlockId| self.forest.innermost[b as usize] == loop_id;
        l.blocks.iter().all(innermost)
            && l.blocks.iter().any(|&b| {
                let mut i = body.blocks[b as usize].first;
                while let Some(inst) = body.instructions.get(i as usize) {
                    if let Some((sum, ..)) = self.counted(loop_id, inst)
                        && self.sum_in_loop(loop_id, sum).is_some_and(|sum| {
                            sum.ops
                                .iter()
                                .take(2)
                                .any(|&v| v.is(ValueKind::Temp) && self.outside(loop_id, v))
                        })
                    {
                        return true;
                    }
                    i = inst.next;
                }
                false
            })
    }

    /// Collects the indexes whose sums nothing else reads.
    fn read_sites(&mut self, loop_id: u32) -> Result<Vec<Site>, BadAlloc> {
        let mut sites: Vec<Site> = Vec::new();
        let body = &*self.c.body;
        for &b in &self.forest.loops[loop_id as usize].blocks {
            if !self.in_each_round(loop_id, b) {
                continue;
            }
            let mut i = body.blocks[b as usize].first;
            while let Some(inst) = body.instructions.get(i as usize) {
                if let Some((sum, r#type, product)) = self.counted(loop_id, inst)
                    && let Some(parts) = self.parts_of(loop_id, sum)
                    && parts
                        .offset
                        .checked_mul(storage_bytes(r#type) as i64)
                        .is_some_and(|bytes| i32::try_from(bytes).is_ok())
                {
                    if sites.len() == kIndexSites {
                        return Ok(Vec::new());
                    }
                    let sum = sum.index;
                    vector::push(
                        &mut sites,
                        Site {
                            id: i,
                            parts,
                            r#type,
                            sum,
                            product,
                        },
                    )?;
                }
                i = inst.next;
            }
        }
        if sites.is_empty() {
            return Ok(sites);
        }
        self.read_uses()?;
        let all = |t: TempId, readers: usize| self.uses[t as usize] as usize == readers;
        let mut products: Vec<(TempId, TempId)> = Vec::new();
        for site in sites.iter().filter(|s| s.product != kNoId) {
            let product = (site.product, site.sum);
            if !products.contains(&product)
                && all(
                    site.product,
                    sites.iter().filter(|s| s.product == site.product).count(),
                )
            {
                vector::push(&mut products, product)?;
            }
        }
        let lone = |sum: TempId| {
            let direct = sites
                .iter()
                .filter(|s| s.sum == sum && s.product == kNoId)
                .count();
            all(
                sum,
                direct + products.iter().filter(|&&(_, s)| s == sum).count(),
            )
        };
        let mut kept: Vec<Site> = Vec::new();
        for &site in sites.iter().filter(|s| lone(s.sum)) {
            vector::push(&mut kept, site)?;
        }
        // A counter that goes down costs a step of its own. Two instructions
        // make `fixed - i` on x86-64 and one elsewhere.
        let target = self.c.program().target;
        if is_aarch64(target) || is_wasm(target) {
            let first = kept.iter().find(|s| s.parts.down).map(|s| s.sum);
            if !kept.iter().any(|s| s.parts.down && Some(s.sum) != first) {
                kept.retain(|s| !s.parts.down);
            }
        }
        Ok(kept)
    }

    /// `base` with the fixed terms added, before the loop.
    fn moved_pointer(
        &mut self,
        loop_id: u32,
        index: &Instruction,
        r#type: Type,
        fixed: [FixedTerm; kFixedTerms],
        moved: &mut Vec<Moved>,
    ) -> Result<Option<Value>, BadAlloc> {
        if fixed[0].0.is(ValueKind::None) {
            return Ok(Some(index.ops[0]));
        }
        if let Some(known) = moved
            .iter()
            .find(|m| m.r#type == r#type && m.base == index.ops[0] && m.fixed == fixed)
        {
            return Ok(Some(known.pointer));
        }
        if moved.len() == kMovedPointers {
            return Ok(None);
        }
        let i64 = Type::scalar(TypeKind::I64);
        let preheader = self.forest.loops[loop_id as usize].preheader;
        let mut at = previous_in_block(
            &self.c.body,
            preheader,
            self.c.body.blocks[preheader as usize].last,
        );
        let mut sum = Value::none();
        for (term, negative) in fixed {
            if term.is(ValueKind::None) {
                break;
            }
            if sum.is(ValueKind::None) && !negative {
                sum = term;
                continue;
            }
            let mut add = make_instruction(Opcode::Binary, i64);
            add.sub = if negative {
                BinaryOp::Sub.0
            } else {
                BinaryOp::Add.0
            };
            add.ops[0] = if sum.is(ValueKind::None) {
                integer_value(&mut self.c.body, integer_literal(0))?
            } else {
                sum
            };
            add.ops[1] = term;
            sum = self.c.emit_after(preheader, &mut at, add, i64)?;
        }
        let mut pointer = *index;
        pointer.r#type = r#type;
        pointer.ops[1] = sum;
        pointer.set_index_bounds(IndexBounds::None);
        let result = self.c.body.temps[index.result as usize].r#type;
        let pointer = self.c.emit_after(preheader, &mut at, pointer, result)?;
        vector::push(
            moved,
            Moved {
                r#type,
                base: index.ops[0],
                fixed,
                pointer,
            },
        )?;
        Ok(Some(pointer))
    }

    /// The counter that goes down as `counter` goes up.
    fn counter_down(&mut self, loop_id: u32, counter: usize) -> Result<Value, BadAlloc> {
        if let Some(known) = self.scaled.iter().find(|s| s.counter == counter as u32) {
            return Ok(Value::temp(known.phi));
        }
        let factor = integer_value(&mut self.c.body, integer_literal(-1))?;
        let s = self.scaled.len();
        vector::push(
            &mut self.scaled,
            Scaled {
                counter: counter as u32,
                factor,
                offset: Value::none(),
                r#type: Type::scalar(TypeKind::I64),
                extended: false,
                phi: 0,
                next: 0,
                by: Value::none(),
            },
        )?;
        self.add_counter(loop_id, s, false)?;
        Ok(Value::temp(self.scaled[s].phi))
    }

    /// Moves the fixed parts of the indexes of an innermost loop in front of it.
    pub(super) fn move_fixed_index_parts(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        if !self.indexes_a_sum(loop_id) || self.calls_in_each_round(loop_id) {
            return Ok(());
        }
        self.read_counters(loop_id, false)?;
        self.counters
            .retain(|c| self.c.body.temps[c.phi as usize].r#type.kind() == TypeKind::I64);
        if self.counters.is_empty() {
            return Ok(());
        }
        let sites = self.read_sites(loop_id)?;
        self.scaled.clear();
        let mut moved = Vec::new();
        // The last place of `pointer[counter]`, which its neighbours share.
        let mut shared: Vec<(Value, Value, BlockId, Value)> = Vec::new();
        for Site {
            id, parts, r#type, ..
        } in sites
        {
            let index = self.c.body.instructions[id as usize];
            let Some(pointer) =
                self.moved_pointer(loop_id, &index, r#type, parts.fixed, &mut moved)?
            else {
                continue;
            };
            let counter = if parts.down {
                self.counter_down(loop_id, parts.counter)?
            } else {
                Value::temp(self.counters[parts.counter].phi)
            };
            let mut ops = [pointer, counter];
            let block = self.c.block_of[id as usize];
            if parts.offset == 0 {
                let place = Value::temp(index.result);
                vector::push(&mut shared, (pointer, counter, block, place))?;
            } else {
                let known = shared
                    .iter()
                    .find(|&&(p, c, b, _)| (p, c, b) == (pointer, counter, block));
                let place = if let Some(&(.., place)) = known {
                    place
                } else {
                    let mut at = previous_in_block(&self.c.body, block, id);
                    let mut first = index;
                    [first.ops[0], first.ops[1]] = ops;
                    first.r#type = r#type;
                    first.set_index_bounds(IndexBounds::None);
                    let result = self.c.body.temps[index.result as usize].r#type;
                    let place = self.c.emit_after(block, &mut at, first, result)?;
                    vector::push(&mut shared, (pointer, counter, block, place))?;
                    place
                };
                ops = [
                    place,
                    integer_value(&mut self.c.body, integer_literal(parts.offset))?,
                ];
            }
            let inst = &mut self.c.body.instructions[id as usize];
            [inst.ops[0], inst.ops[1]] = ops;
            inst.r#type = r#type;
            inst.set_index_bounds(IndexBounds::None);
            self.changed = true;
        }
        Ok(())
    }
}
