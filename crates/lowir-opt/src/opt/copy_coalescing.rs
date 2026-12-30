use super::function_ir_h::*;
use super::ir_symbol_model_h::{PALM_EXCLUSIVE, PALM_NOALIAS};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_builder_h::FunctionBuilder;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::HeldBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h::is_aarch64;
use crate::compat::indexed::{DenseSlice, IndexSpace};
use crate::compat::{BadAlloc, vector};
use std::convert::Infallible;
use std::mem;

#[repr(C)]
#[derive(Clone, Copy)]
struct Rooted {
    root: Value,
    offset: i64,
}
impl Default for Rooted {
    fn default() -> Self {
        Self {
            root: Value::none(),
            offset: 0,
        }
    }
}
// Clang inlines rooted into every caller (the source binary keeps no
// out-of-line copy): each caller then drops the root pieces, the Symbol test
// and the offset arithmetic it never reads, and the operand scans pay no call.
#[inline(always)]
fn rooted(body: &FunctionBody, mut v: Value) -> Option<Rooted> {
    if v.is(ValueKind::Slot) || v.is(ValueKind::Symbol) {
        return Some(Rooted { root: v, offset: 0 });
    }
    if !v.is(ValueKind::Temp) {
        return None;
    }
    let mut offset = 0i64;
    let instructions = InstructionWindow::new(body);
    for _step in 0..8 {
        if v.is(ValueKind::Slot)
            || v.is(ValueKind::Symbol)
            || (v.is(ValueKind::Temp) && v.index < body.parameter_count)
        {
            return Some(Rooted { root: v, offset });
        }
        if !v.is(ValueKind::Temp) {
            return None;
        }
        let def = instructions.link(body.temps[v.index as usize].def)?;
        if def.op == Opcode::Addr || (def.op == Opcode::Copy && def.r#type.is_pointer()) {
            v = def.ops[0];
        } else if def.op == Opcode::Index && def.ops[1].is(ValueKind::Integer) {
            offset = offset.wrapping_add(
                (body.literals[def.ops[1].index as usize].low as i64)
                    .wrapping_mul(storage_bytes(def.r#type) as i64),
            );
            v = def.ops[0];
        } else {
            return None;
        }
    }
    None
}
/// Strips constant and dynamic address projections to reach an allocation base.
fn pointer_base(body: &FunctionBody, v: Value) -> Value {
    walk_to_base(body, v).0
}
/// What eight steps lead to from the address `v`, and whether it is the base.
fn walk_to_base(body: &FunctionBody, mut v: Value) -> (Value, bool) {
    let instructions = InstructionWindow::new(body);
    let mut steps = 0;
    loop {
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return (v, true);
        }
        let Some(def) = instructions.link(body.temps[v.index as usize].def) else {
            return (v, true);
        };
        if def.op != Opcode::Addr
            && def.op != Opcode::Index
            && (def.op != Opcode::Copy || !def.r#type.is_pointer())
        {
            return (v, true);
        }
        if steps == 8 {
            return (v, false);
        }
        steps += 1;
        v = def.ops[0];
    }
}
/// Whether `address` is not made from the address of `slot`, which has not
/// escaped.
fn points_elsewhere(body: &FunctionBody, address: Value, slot: Value) -> bool {
    known_base(body, address).is_some_and(|base| base != slot)
}
/// The [`pointer_base`] of `v`, unless the search gave up on a long chain, where
/// more steps may lead to a slot.
fn known_base(body: &FunctionBody, v: Value) -> Option<Value> {
    let (base, found) = walk_to_base(body, v);
    found.then_some(base)
}
/// The symbol whose storage an object copy reads from its start.
fn copied_symbol(body: &FunctionBody, copy: &Instruction) -> Option<Value> {
    let from = rooted(body, copy.ops[0])?;
    (from.root.is(ValueKind::Symbol) && from.offset == 0).then_some(from.root)
}

#[inline(always)]
fn rooted_dense<'i, 't, 'l>(
    (inst_sp, temp_sp, lit_sp): (IndexSpace<'i>, IndexSpace<'t>, IndexSpace<'l>),
    instructions: DenseSlice<'i, '_, Instruction>,
    temps: DenseSlice<'t, '_, Temp>,
    literals: DenseSlice<'l, '_, Literal>,
    parameter_count: u32,
    mut v: Value,
) -> Option<Rooted> {
    if v.is(ValueKind::Slot) || v.is(ValueKind::Symbol) {
        return Some(Rooted { root: v, offset: 0 });
    }
    if !v.is(ValueKind::Temp) {
        return None;
    }
    let mut offset = 0i64;
    for _step in 0..8 {
        if v.is(ValueKind::Slot)
            || v.is(ValueKind::Symbol)
            || (v.is(ValueKind::Temp) && v.index < parameter_count)
        {
            return Some(Rooted { root: v, offset });
        }
        if !v.is(ValueKind::Temp) {
            return None;
        }
        let def_id = inst_sp.next_link(temps[temp_sp.expect(v.index)].def)?;
        let def = &instructions[def_id];
        if def.op == Opcode::Addr || (def.op == Opcode::Copy && def.r#type.is_pointer()) {
            v = def.ops[0];
        } else if def.op == Opcode::Index && def.ops[1].is(ValueKind::Integer) {
            offset = offset.wrapping_add(
                (literals[lit_sp.expect(def.ops[1].index)].low as i64)
                    .wrapping_mul(storage_bytes(def.r#type) as i64),
            );
            v = def.ops[0];
        } else {
            return None;
        }
    }
    None
}
// An object that a few stores can fill whole.
fn small_object(slot: &Slot) -> bool {
    slot.r#type.is_object() && storage_bytes(slot.r#type) <= 64
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Pending {
    copy: InstId,
    slot: u32,
    offset: i64,
    written: bool,
}
const kPendingCopies: usize = 8;
#[repr(C)]
#[derive(Clone, Copy)]
struct Pair {
    load: InstId,
    store: InstId,
    from: Rooted,
    to: Rooted,
    source: Value,
    destination: Value,
    bytes: u64,
}
impl Default for Pair {
    fn default() -> Self {
        Self {
            load: kNoId,
            store: kNoId,
            from: Rooted::default(),
            to: Rooted::default(),
            source: Value::none(),
            destination: Value::none(),
            bytes: 0,
        }
    }
}
// The pass borrows its context for its whole life and reaches the statistics
// through it.
struct CopyCoalescing<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    result_bytes: u64,
    uses: Vec<u32>,
    slot_uses: Vec<u32>,
    escaped: Vec<u8>,
    dead: Vec<u8>,
    // What the body held on entry: a store, a block copy.
    copies: bool,
    pending: Vec<Pending>,
    merges: u32,
    /// Whether a copy reads the original of a slot that has other uses.
    shared_forwarded: bool,
    changed: bool,
}
impl HeldBody for CopyCoalescing<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        &self.c.body
    }
    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        &mut self.c.body
    }
}
impl<'a, 'ctx> CopyCoalescing<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        let result_bytes = exclusive_result_bytes(context.program(), context.symbol);
        Self {
            c: context,
            result_bytes,
            uses: Vec::new(),
            slot_uses: Vec::new(),
            escaped: Vec::new(),
            dead: Vec::new(),
            pending: Vec::new(),
            copies: false,
            merges: 0,
            shared_forwarded: false,
            changed: false,
        }
    }
    /// Whether the objects at `a` and `b`, one of which is written, are
    /// different ones.
    fn disjoint(&self, a: Value, b: Value) -> bool {
        if a == b {
            return false;
        }
        let named_a = a.is(ValueKind::Slot) || a.is(ValueKind::Symbol);
        let named_b = b.is(ValueKind::Slot) || b.is(ValueKind::Symbol);
        if named_a && named_b {
            return true;
        }
        if (a.is(ValueKind::Slot)
            && (a.index as usize) < self.escaped.len()
            && self.escaped[a.index as usize] == 0)
            || (b.is(ValueKind::Slot)
                && (b.index as usize) < self.escaped.len()
                && self.escaped[b.index as usize] == 0)
        {
            return true;
        }
        if allocation_apart(self.c.program(), self.body(), a, b) {
            return true;
        }
        if a.is(ValueKind::Temp) && b.is(ValueKind::Temp) {
            let program = self.c.program();
            let sig = &program.signatures[program.functions
                [program.symbols[self.c.symbol as usize].detail as usize]
                .signature as usize];
            let params = program.parameter_list(sig);
            if a.index >= sig.parameter_count || b.index >= sig.parameter_count {
                return false;
            }
            let [a, b] = [a, b].map(|v| params[v.index as usize].metadata.alias);
            return a == PALM_EXCLUSIVE
                || b == PALM_EXCLUSIVE
                || (a == PALM_NOALIAS && b == PALM_NOALIAS);
        }
        false
    }
    fn slot_apart_from_param(&self, a: Value, b: Value) -> bool {
        let params = self.body().parameter_count;
        (a.is(ValueKind::Slot) && b.is(ValueKind::Temp) && b.index < params)
            || (b.is(ValueKind::Slot) && a.is(ValueKind::Temp) && a.index < params)
    }

    // Inline as in the source binary (its in-class definition has no
    // out-of-line copy), so callers' Rooted locals need not live in memory.
    #[inline(always)]
    fn disjoint_rooted(&self, a: &Rooted, b: &Rooted, bytes: u64) -> bool {
        let parameters = self.body().parameter_count;
        self.disjoint(a.root, b.root)
            || exclusive_result_apart(
                self.result_bytes,
                a.root,
                a.offset,
                bytes,
                b.root,
                parameters,
            )
            || exclusive_result_apart(
                self.result_bytes,
                b.root,
                b.offset,
                bytes,
                a.root,
                parameters,
            )
    }
    fn flush(&mut self, block: BlockId, run: &mut Vec<Pair>) -> Result<(), BadAlloc> {
        let b = &mut *self.c.body;
        let mut k = 0;
        while k < run.len() && run.len() >= 2 {
            let v = b.instructions[run[k].load as usize].result;
            if self.uses[v as usize] != 1 {
                let mut i = b.instructions[run[k].load as usize].next;
                while i != kNoId && i != run.last().unwrap().store {
                    let mut used = false;
                    let Ok(()) = for_each_operand_const(
                        b,
                        &b.instructions[i as usize],
                        #[inline(always)]
                        |x| -> Result<(), Infallible> {
                            used = used || (x.is(ValueKind::Temp) && x.index == v);
                            Ok(())
                        },
                    );
                    if used && i != run[k].store {
                        run.clear();
                        return Ok(());
                    }
                    i = b.instructions[i as usize].next;
                }
            }
            k += 1;
        }
        if run.len() >= 2 {
            let mut bytes = 0u64;
            for p in run.iter() {
                bytes = bytes.wrapping_add(p.bytes);
            }
            let mut copy = make_instruction(Opcode::CopyObject, Type::scalar(TypeKind::Void));
            copy.ops[0] = run[0].source;
            copy.ops[1] = run[0].destination;
            copy.immediate = bytes as i64;
            copy.sub = run[0].bytes.trailing_zeros() as u8;
            copy.location = b.instructions[run.last().unwrap().store as usize].location;
            let id = append_instruction(b, copy);
            let id = crate::compat::cpp_try!(id);
            insert_after(b, block, run.last().unwrap().store, id);
            let mut after = id;
            for p in run.iter() {
                self.dead[p.store as usize] = 1;
                if self.uses[b.instructions[p.load as usize].result as usize] == 1 {
                    self.dead[p.load as usize] = 1;
                    continue;
                }
                let mut reread = b.instructions[p.load as usize];
                reread.ops[0] = p.destination;
                reread.flags = (reread.flags & !IF_TYPED.0)
                    | (b.instructions[p.store as usize].flags & IF_TYPED.0);
                let at = append_instruction(b, reread);
                let at = crate::compat::cpp_try!(at);
                b.temps[reread.result as usize].def = at;
                insert_after(b, block, after, at);
                after = at;
                crate::compat::cpp_try!(vector::resize(&mut self.dead, b.instructions.len(), 0));
                self.dead[p.load as usize] = 1;
            }
            self.merges = self.merges.wrapping_add(1);
            self.changed = true;
            stores_removed(self.c.stats);
        }
        run.clear();
        Ok(())
    }
    fn forward_object_return(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let b = &mut *self.c.body;
        let copy = b.instructions[id as usize];
        let source = copy.ops[0];
        let destination = copy.ops[1];
        if copy.next == kNoId
            || copy.flags & IF_VOLATILE.0 != 0
            || !source.is(ValueKind::Temp)
            || !b.temps[source.index as usize].r#type.is_pointer()
        {
            return Ok(false);
        }
        let ret = b.instructions[copy.next as usize];
        let slot = ret.ops[0];
        if ret.op != Opcode::Return
            || !ret.r#type.is_object()
            || !slot.is(ValueKind::Slot)
            || self.escaped[slot.index as usize] != 0
            || b.slots[slot.index as usize].r#type != ret.r#type
            || copy.immediate != storage_bytes(ret.r#type) as i64
        {
            return Ok(false);
        }
        if destination != slot {
            let addr = if destination.is(ValueKind::Temp) {
                b.temps[destination.index as usize].def
            } else {
                kNoId
            };
            if addr == kNoId
                || b.instructions[addr as usize].op != Opcode::Addr
                || b.instructions[addr as usize].ops[0] != slot
            {
                return Ok(false);
            }
        }
        let mut load = make_instruction(Opcode::Load, ret.r#type);
        load.ops[0] = source;
        load.next = copy.next;
        load.location = copy.location;
        load.result = crate::compat::cpp_try!(append_temp(b, ret.r#type, id));
        b.instructions[copy.next as usize].ops[0] = Value::temp(load.result);
        b.instructions[id as usize] = load;
        stores_removed(self.c.stats);
        Ok(true)
    }
    #[inline(never)]
    fn forward_copies(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        let (mut changed, mut removed) = (false, false);
        let fold_return = self.c.level >= 3 && is_aarch64(self.c.program().target);
        self.pending.clear();
        if self.dead.len() < self.body().instructions.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.dead,
                self.c.body.instructions.len(),
                0
            ));
        }
        let mut i = self.body().blocks[block as usize].first;
        loop {
            if self.pending.is_empty() {
                let b = &*self.c.body;
                let instructions = InstructionWindow::new(b);
                while let Some(inst) = instructions.link(i) {
                    if inst.op == Opcode::CopyObject {
                        break;
                    }
                    i = inst.next;
                }
            }
            let (next_id, is_copy_object) = {
                let b = &*self.c.body;
                let Some(inst) = InstructionWindow::new(b).link(i) else {
                    break;
                };
                (inst.next, inst.op == Opcode::CopyObject)
            };
            if fold_return
                && is_copy_object
                && crate::compat::cpp_try!(self.forward_object_return(i))
            {
                changed = true;
                i = next_id;
                continue;
            }
            let b = &*self.c.body;
            let inst = &b.instructions[i as usize];
            if inst.op == Opcode::CopyObject
                && inst.flags & IF_VOLATILE.0 == 0
                && inst.next != kNoId
                && b.instructions[inst.next as usize].op == Opcode::Load
                && let Some(to) = rooted(b, inst.ops[1])
                && to.root.is(ValueKind::Slot)
                && to.offset == 0
                && self.escaped[to.root.index as usize] == 0
            {
                let slot = b.slots[to.root.index as usize].r#type;
                let next = inst.next;
                let read = &b.instructions[next as usize];
                // A whole object copied into a private slot and immediately
                // read as a scalar can travel through the load's SSA value.
                // Keep the store for later reads of the snapshot.
                let object = self.c.level >= 3 && slot.is_object();
                let ty = if object { read.r#type } else { slot };
                let bits = if ty.is_pointer() {
                    64
                } else {
                    integer_bits(ty.kind())
                };
                let source = !inst.ops[0].is(ValueKind::Temp)
                    || b.temps[inst.ops[0].index as usize].r#type.is_pointer();
                if source
                    && (8..=64).contains(&bits)
                    && u64::from(bits) == 8 * storage_bytes(ty)
                    && inst.immediate == storage_bytes(ty) as i64
                    && read.r#type == ty
                    && (read.ops[0] == to.root || (object && read.ops[0] == inst.ops[1]))
                    && (!object || storage_bytes(slot) == storage_bytes(ty))
                    && read.flags & IF_VOLATILE.0 == 0
                {
                    let value = read.result;
                    let location = inst.location;
                    let mut load = make_instruction(Opcode::Load, ty);
                    load.ops[0] = inst.ops[0];
                    load.result = value;
                    load.location = location;
                    load.next = next;
                    let mut store = make_instruction(Opcode::Store, ty);
                    store.ops[0] = Value::temp(value);
                    store.ops[1] = if object { inst.ops[1] } else { to.root };
                    store.location = location;
                    store.next = read.next;
                    let b = &mut *self.c.body;
                    b.instructions[i as usize] = load;
                    b.instructions[next as usize] = store;
                    b.temps[value as usize].def = i;
                    self.pending.clear();
                    changed = true;
                    i = next_id;
                    continue;
                }
            }
            let mut waiting = self.pending.len();
            let mut from_slot = kNoId;
            let mut from_offset = 0i64;
            let mut reads_slot = inst.op == Opcode::Return && inst.ops[0].is(ValueKind::Slot);
            if inst.op == Opcode::CopyObject
                && !self.pending.is_empty()
                && let Some(from) = rooted(b, inst.ops[0])
                && from.root.is(ValueKind::Slot)
            {
                reads_slot = true;
                from_slot = from.root.index;
                from_offset = from.offset;
            }
            if reads_slot {
                let slot = if inst.op == Opcode::Return {
                    inst.ops[0].index
                } else {
                    from_slot
                };
                for (k, store) in self.pending.iter().enumerate() {
                    if store.slot == slot && store.offset == from_offset {
                        waiting = k;
                    }
                }
            }
            if inst.op == Opcode::CopyObject
                && waiting != self.pending.len()
                && inst.flags & IF_VOLATILE.0 == 0
            {
                let copy_id = self.pending[waiting].copy;
                let pending_slot = self.pending[waiting].slot;
                let only_two = self.slot_uses[pending_slot as usize] == 2;
                let head = &b.instructions[copy_id as usize];
                let source = head.ops[0];
                let value =
                    source.is(ValueKind::Temp) && b.temps[source.index as usize].r#type.is_object();
                let bytes = inst.immediate.min(head.immediate) as u64;
                let to_rooted = rooted(b, inst.ops[1]);
                // Nothing but the slot itself points into a private slot, and
                // the two ends of one copy must not overlap.
                let private_to = to_rooted.is_some_and(|to| {
                    to.root.is(ValueKind::Slot)
                        && (to.root.index as usize) < self.escaped.len()
                        && self.escaped[to.root.index as usize] == 0
                        && points_elsewhere(b, source, to.root)
                });
                // An incoming pointer cannot point into a local slot
                // allocated by this invocation. Dynamic indexing of the
                // destination can otherwise make it look escaped.
                let incoming = self.c.level >= 3
                    && source.is(ValueKind::Temp)
                    && source.index < b.parameter_count
                    && head.immediate == inst.immediate
                    && super::target_model_h::is_linux64_or_wasm(self.c.program().target)
                    && to_rooted.is_some_and(|to| to.offset == 0 && to.root.is(ValueKind::Slot));
                // A slot with more uses stays: this copy only reads the
                // original instead, which has the same bytes as long as
                // neither has been written.
                let can_forward =
                    only_two || (self.c.level >= 3 && !value && head.immediate >= inst.immediate);
                if can_forward
                    && ((value && only_two)
                        || (!self.pending[waiting].written
                            && (private_to
                                || incoming
                                || allocation_apart(
                                    self.c.program(),
                                    b,
                                    pointer_base(b, source),
                                    pointer_base(b, inst.ops[1]),
                                )
                                || to_rooted.is_some_and(|to| {
                                    rooted(b, source).is_some_and(|origin| {
                                        self.disjoint_rooted(&origin, &to, bytes)
                                            || self.slot_apart_from_param(origin.root, to.root)
                                    })
                                }))))
                {
                    // head is an earlier copy, never this instruction.
                    let sub = inst.sub.min(head.sub);
                    let edited = &mut self.body_mut().instructions[i as usize];
                    edited.ops[0] = source;
                    edited.immediate = bytes as i64;
                    edited.sub = sub;
                    if only_two {
                        self.dead[copy_id as usize] = 1;
                        self.pending.remove(waiting);
                        removed = true;
                    } else {
                        self.shared_forwarded = true;
                    }
                    stores_removed(self.c.stats);
                    changed = true;
                    waiting = self.pending.len();
                }
            }
            let b = &*self.c.body;
            let inst = &b.instructions[i as usize];
            if inst.op == Opcode::Return
                && waiting != self.pending.len()
                && !self.pending[waiting].written
                && self.slot_uses[self.pending[waiting].slot as usize] == 2
                && self.escaped[self.pending[waiting].slot as usize] == 0
                && let Some(origin) = rooted(
                    b,
                    b.instructions[self.pending[waiting].copy as usize].ops[0],
                )
                && origin.root.is(ValueKind::Slot)
                && origin.offset == 0
                && storage_bytes(b.slots[origin.root.index as usize].r#type)
                    == b.instructions[self.pending[waiting].copy as usize].immediate as u64
                && storage_bytes(b.slots[inst.ops[0].index as usize].r#type)
                    == b.instructions[self.pending[waiting].copy as usize].immediate as u64
            {
                let copy_id = self.pending[waiting].copy;
                self.body_mut().instructions[i as usize].ops[0] = origin.root;
                self.dead[copy_id as usize] = 1;
                self.pending.remove(waiting);
                stores_removed(self.c.stats);
                changed = true;
                removed = true;
                i = next_id;
                continue;
            }
            crate::compat::cpp_try!(self.track_pending_copies(i));
            i = next_id;
        }
        if !removed {
            return Ok(changed);
        }
        let b = &mut *self.c.body;
        let mut prev = kNoId;
        let mut i = b.blocks[block as usize].first;
        while i != kNoId {
            let next = b.instructions[i as usize].next;
            if self.dead[i as usize] != 0 {
                unlink_after(b, block, prev, i);
                self.dead[i as usize] = 0;
            } else {
                prev = i;
            }
            i = next;
        }
        Ok(changed)
    }

    /// Whether `inst` may change the `bytes` at `origin` that a copy reads.
    fn writes_original(&self, inst: &Instruction, origin: Option<Rooted>, bytes: u64) -> bool {
        let b = self.body();
        let to = match inst.op {
            Opcode::Store | Opcode::CopyObject => rooted(b, inst.ops[1]),
            Opcode::ZeroInit => rooted(b, inst.ops[0]),
            _ if !may_write_memory(self.c.program(), inst) => return false,
            _ => None,
        };
        if let Some(origin) = origin
            && origin.root.is(ValueKind::Temp)
            && to.is_none_or(|to| to.root != origin.root)
            && unchanged_argument(
                self.c.program(),
                self.c.symbol,
                origin.root.index,
                origin.offset,
                bytes,
            )
        {
            return false;
        }
        // A write that is not traced still misses a private slot.
        let private = |object: &Rooted| {
            object.root.is(ValueKind::Slot)
                && (object.root.index as usize) < self.escaped.len()
                && self.escaped[object.root.index as usize] == 0
        };
        match (origin, to) {
            (Some(origin), Some(to)) => {
                let written = match inst.op {
                    Opcode::Store => storage_bytes(inst.r#type),
                    _ => inst.immediate as u64,
                };
                !(self.disjoint_rooted(&origin, &to, bytes.max(written))
                    || self.slot_apart_from_param(origin.root, to.root))
            }
            (Some(known), None) | (None, Some(known)) => !private(&known),
            (None, None) => true,
        }
    }

    fn track_pending_copies(&mut self, i: InstId) -> Result<(), BadAlloc> {
        let inst = &self.c.body.instructions[i as usize];
        if !self.pending.is_empty()
            && (inst.op == Opcode::Store
                || inst.op == Opcode::CopyObject
                || inst.op == Opcode::ZeroInit
                || may_write_memory(self.c.program(), inst))
        {
            let mut k = 0;
            while k < self.pending.len() {
                let b = &*self.c.body;
                let copy = &b.instructions[self.pending[k].copy as usize];
                let slot_target = Rooted {
                    root: Value::slot(self.pending[k].slot),
                    offset: self.pending[k].offset,
                };
                if self.writes_original(
                    &b.instructions[i as usize],
                    Some(slot_target),
                    copy.immediate as u64,
                ) {
                    self.pending.remove(k);
                    continue;
                }
                if !self.pending[k].written {
                    let hit = self.writes_original(
                        &b.instructions[i as usize],
                        rooted(b, copy.ops[0]),
                        copy.immediate as u64,
                    );
                    self.pending[k].written = hit;
                }
                k += 1;
            }
        }
        let b = &*self.c.body;
        let inst = &b.instructions[i as usize];
        if inst.op == Opcode::CopyObject
            && inst.flags & IF_VOLATILE.0 == 0
            && let Some(to) = rooted(b, inst.ops[1])
            && to.root.is(ValueKind::Slot)
            && to.offset >= 0
            && (to.offset as u64)
                .checked_add(inst.immediate as u64)
                .is_some_and(|end| end <= storage_bytes(b.slots[to.root.index as usize].r#type))
        {
            let mut k = 0;
            while k < self.pending.len() {
                if self.pending[k].slot == to.root.index {
                    self.pending.remove(k);
                } else {
                    k += 1;
                }
            }
            if self.pending.len() == kPendingCopies {
                self.pending.remove(0);
            }
            crate::compat::cpp_try!(vector::push(
                &mut self.pending,
                Pending {
                    copy: i,
                    slot: to.root.index,
                    offset: to.offset,
                    written: false
                }
            ));
        }

        Ok(())
    }

    #[inline(never)]
    // The small objects that a zero is stored into: only such a store becomes
    // a fill. Empty if there is none.
    fn zeroed_slots(&self) -> Result<Vec<u8>, BadAlloc> {
        let b = &*self.c.body;
        let mut zeroed = Vec::new();
        if !b.slots.iter().any(small_object) {
            return Ok(zeroed);
        }
        for &block in &b.layout {
            let mut i = b.blocks[block as usize].first;
            while let Some(inst) = b.instructions.get(i as usize) {
                i = inst.next;
                if inst.op != Opcode::Store || !inst.ops[0].is(ValueKind::Integer) {
                    continue;
                }
                let value = b.literals[inst.ops[0].index as usize];
                if value.low == 0
                    && value.high == 0
                    && let Some(r) = rooted(b, inst.ops[1])
                    && r.root.is(ValueKind::Slot)
                    && small_object(&b.slots[r.root.index as usize])
                {
                    if zeroed.is_empty() {
                        vector::assign(&mut zeroed, b.slots.len(), 0u8)?;
                    }
                    zeroed[r.root.index as usize] = 1;
                }
            }
        }
        Ok(zeroed)
    }
    fn zero_fill_slots(&mut self) -> Result<bool, BadAlloc> {
        let mut ok = self.zeroed_slots()?;
        if ok.is_empty() {
            return Ok(false);
        }
        let b = &*self.c.body;
        let uses_vec = &self.uses;
        let n = b.slots.len();
        IndexSpace::with5(
            b.blocks.len(),
            b.instructions.len(),
            b.temps.len(),
            b.slots.len(),
            b.literals.len(),
            |blk_sp, inst_sp, temp_sp, slot_sp, lit_sp| {
                let blocks = blk_sp.slice(&b.blocks);
                let instructions = inst_sp.slice(&b.instructions);
                let temps = temp_sp.slice(&b.temps);
                let literals = lit_sp.slice(&b.literals);
                let uses = temp_sp.slice(uses_vec);
                let layout_d = blk_sp.validate_slice(&b.layout);
                let mut ok_d = slot_sp.slice_mut(&mut ok);
                let param_count = b.parameter_count;
                let zero_literal = {
                    #[inline(always)]
                    |v: Value| {
                        if !v.is(ValueKind::Integer) {
                            return false;
                        }
                        let lit = literals[lit_sp.expect(v.index)];
                        lit.low == 0 && lit.high == 0
                    }
                };
                for &block in layout_d {
                    let mut i = blocks[block].first;
                    while let Some(id) = inst_sp.next_link(i) {
                        let inst = &instructions[id];
                        if !((inst.op == Opcode::Addr
                            || inst.op == Opcode::Index
                            || inst.op == Opcode::Copy)
                            && temp_sp.next_link(inst.result).is_some_and(|r| uses[r] == 0))
                        {
                            let mut position = 0u32;
                            let Ok(()) = for_each_operand_const(
                                b,
                                inst,
                                #[inline(always)]
                                |v| -> Result<(), Infallible> {
                                    let at = position;
                                    position = position.wrapping_add(1);
                                    let Some(r) = rooted_dense(
                                        (inst_sp, temp_sp, lit_sp),
                                        instructions,
                                        temps,
                                        literals,
                                        param_count,
                                        *v,
                                    ) else {
                                        return Ok(());
                                    };
                                    if !r.root.is(ValueKind::Slot) {
                                        return Ok(());
                                    }
                                    let slot = slot_sp.expect(r.root.index);
                                    let address_of_load = inst.op == Opcode::Load
                                        && at == 0
                                        && (inst.flags & IF_VOLATILE.0) == 0;
                                    let zero_store = inst.op == Opcode::Store
                                        && at == 1
                                        && zero_literal(inst.ops[0])
                                        && (inst.flags & IF_VOLATILE.0) == 0
                                        && (inst.r#type.is_integer() || inst.r#type.is_pointer());
                                    let copy_source = inst.op == Opcode::CopyObject && at == 0;
                                    let zeroing = inst.op == Opcode::ZeroInit && at == 0;
                                    let returned =
                                        inst.op == Opcode::Return && v.is(ValueKind::Slot);
                                    let step = at == 0
                                        && inst.result != kNoId
                                        && (inst.op == Opcode::Addr
                                            || inst.op == Opcode::Index
                                            || (inst.op == Opcode::Copy
                                                && inst.r#type.is_pointer()))
                                        && rooted_dense(
                                            (inst_sp, temp_sp, lit_sp),
                                            instructions,
                                            temps,
                                            literals,
                                            param_count,
                                            Value::temp(inst.result),
                                        )
                                        .is_some();
                                    if !(address_of_load
                                        || zero_store
                                        || copy_source
                                        || zeroing
                                        || returned
                                        || step)
                                    {
                                        ok_d[slot] = 0;
                                    }
                                    Ok(())
                                },
                            );
                        }
                        i = inst.next;
                    }
                }
            },
        );
        let mut changed = false;
        let b = &mut *self.c.body;
        let stats = &mut *self.c.stats;
        for bi in 0..b.layout.len() {
            let block = b.layout[bi];
            let first = b.blocks[block as usize].first;
            let mut done = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut done, n, 0u8));
            let mut prev = kNoId;
            let mut i = first;
            loop {
                let (next, store_addr) = {
                    let Some(inst) = InstructionWindow::new(b).link(i) else {
                        break;
                    };
                    (
                        inst.next,
                        if inst.op == Opcode::Store {
                            Some(inst.ops[1])
                        } else {
                            None
                        },
                    )
                };
                if let Some(addr) = store_addr
                    && let Some(r) = rooted(b, addr)
                    && r.root.is(ValueKind::Slot)
                    && ok[r.root.index as usize] != 0
                {
                    let slot = r.root.index as usize;
                    if done[slot] != 0 {
                        unlink_after(b, block, prev, i);
                        stores_removed(stats);
                        changed = true;
                        i = next;
                        continue;
                    }
                    done[slot] = 1;
                    let size = storage_bytes(b.slots[slot].r#type);
                    let align = b.slots[slot].r#type.align_log2() as u8;
                    let inst = &mut b.instructions[i as usize];
                    inst.op = Opcode::ZeroInit;
                    inst.r#type = Type::scalar(TypeKind::Void);
                    inst.ops[0] = r.root;
                    inst.ops[1] = Value::none();
                    inst.immediate = size as i64;
                    inst.sub = align;
                    changed = true;
                }
                prev = i;
                i = next;
            }
        }
        Ok(changed)
    }
    /// Reads from a constant global what a slot holds of it: every write to
    /// the slot copies the whole of the same one. The global may be aligned
    /// less than the slot, whose address only loads and copies take.
    #[inline(never)]
    fn constant_slots(&mut self) -> Result<bool, BadAlloc> {
        let b = &*self.c.body;
        let program = self.c.program();
        let unwritten = self.c.unwritten().map(|v| v.as_slice());
        let slots = b.slots.len() as u32;
        if slots == 0 || !(self.copies || self.merges != 0) {
            // A constant slot is one a block copy fills from a global.
            return Ok(false);
        }
        let mut fill = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut fill, slots as usize, Value::none()));
        let mut bad = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut bad, slots as usize, 0u8));
        let mut derived = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut derived, b.temps.len(), kNoId));
        IndexSpace::with4(
            b.blocks.len(),
            b.instructions.len(),
            b.temps.len(),
            b.slots.len(),
            |blk_sp, inst_sp, temp_sp, slot_sp| {
                let blocks = blk_sp.slice(&b.blocks);
                let instructions = inst_sp.slice(&b.instructions);
                let slots_d = slot_sp.slice(&b.slots);
                let layout_d = blk_sp.validate_slice(&b.layout);
                let mut derived_d = temp_sp.slice_mut(&mut derived);
                let mut fill_d = slot_sp.slice_mut(&mut fill);
                let mut bad_d = slot_sp.slice_mut(&mut bad);
                #[inline(always)]
                fn slot_of<'t>(
                    temp_sp: IndexSpace<'t>,
                    v: Value,
                    derived_s: DenseSlice<'t, '_, SlotId>,
                ) -> SlotId {
                    if v.is(ValueKind::Slot) {
                        v.index
                    } else if v.is(ValueKind::Temp)
                        && let Some(tid) = temp_sp.get(v.index)
                    {
                        derived_s[tid]
                    } else {
                        kNoId
                    }
                }
                for &block in layout_d {
                    let mut i = blocks[block].first;
                    while let Some(id) = inst_sp.next_link(i) {
                        let inst = &instructions[id];
                        if let Some(res) = temp_sp.next_link(inst.result) {
                            if inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot) {
                                derived_d[res] = inst.ops[0].index;
                            } else if inst.op == Opcode::Index
                                || (inst.op == Opcode::Copy && inst.r#type.is_pointer())
                            {
                                let slot = slot_of(temp_sp, inst.ops[0], derived_d.as_ref());
                                if slot != kNoId {
                                    derived_d[res] = slot;
                                }
                            }
                        }
                        i = inst.next;
                    }
                }
                let derived_s = derived_d.into_shared();
                for &block in layout_d {
                    let mut i = blocks[block].first;
                    while let Some(id) = inst_sp.next_link(i) {
                        let inst = &instructions[id];
                        let step = temp_sp
                            .next_link(inst.result)
                            .is_some_and(|r| derived_s[r] != kNoId);
                        let mut position = 0u32;
                        let Ok(()) = for_each_operand_const(
                            b,
                            inst,
                            #[inline(always)]
                            |v| -> Result<(), Infallible> {
                                let at = position;
                                position = position.wrapping_add(1);
                                let slot = slot_of(temp_sp, *v, derived_s);
                                if slot == kNoId {
                                    return Ok(());
                                }
                                if step && at == 0 {
                                    return Ok(());
                                }
                                if (inst.op == Opcode::Load
                                    && at == 0
                                    && (inst.flags & IF_VOLATILE.0) == 0)
                                    || (inst.op == Opcode::CopyObject && at == 0)
                                {
                                    return Ok(());
                                }
                                let sid = slot_sp.expect(slot);
                                if inst.op == Opcode::CopyObject
                                    && at == 1
                                    && let Some(from) = copied_symbol(b, inst)
                                    && (fill_d[sid] == Value::none() || fill_d[sid] == from)
                                    && let Some(r) = rooted(b, *v)
                                    && r.offset == 0
                                    && inst.immediate as u64 == storage_bytes(slots_d[sid].r#type)
                                    && constant_contents(program, from.index, unwritten)
                                {
                                    fill_d[sid] = from;
                                    return Ok(());
                                }
                                bad_d[sid] = 1;
                                Ok(())
                            },
                        );
                        i = inst.next;
                    }
                }
            },
        );
        let mut changed = false;
        for slot in 0..slots {
            let global = fill[slot as usize];
            if bad[slot as usize] != 0 || global == Value::none() {
                continue;
            }
            let b = self.body_mut();
            // The copies go first: what they write to is found through the
            // slot, which the reads then no longer name.
            for bi in 0..b.layout.len() {
                let block = b.layout[bi];
                let mut prev = kNoId;
                let mut i = b.blocks[block as usize].first;
                while i != kNoId {
                    let inst = &b.instructions[i as usize];
                    let next = inst.next;
                    if inst.op == Opcode::CopyObject
                        && rooted(b, inst.ops[1]).is_some_and(|to| to.root == Value::slot(slot))
                    {
                        unlink_after(b, block, prev, i);
                    } else {
                        prev = i;
                    }
                    i = next;
                }
            }
            for bi in 0..b.layout.len() {
                let mut i = b.blocks[b.layout[bi] as usize].first;
                while i != kNoId {
                    let Ok(()) = for_each_operand_mut(
                        &mut b.operands,
                        &mut b.instructions[i as usize],
                        #[inline(always)]
                        |v| -> Result<(), Infallible> {
                            if *v == Value::slot(slot) {
                                *v = global;
                            }
                            Ok(())
                        },
                    );
                    i = b.instructions[i as usize].next;
                }
            }
            stores_removed(self.c.stats);
            changed = true;
        }
        Ok(changed)
    }
    #[inline(never)]
    fn uniform_slots(&mut self) -> Result<bool, BadAlloc> {
        let b = &*self.c.body;
        if b.slots.is_empty() || b.layout.is_empty() {
            return Ok(false);
        }
        let entry = b.layout[0];
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Fill {
            slot: SlotId,
            inst: InstId,
            byte: u8,
        }
        let mut fills = Vec::new();
        let instructions = InstructionWindow::new(b);
        let mut i = b.blocks[entry as usize].first;
        while let Some(inst) = instructions.link(i) {
            if is_eh_instruction(inst.op) {
                return Ok(false);
            }
            if inst.op == Opcode::Call
                && inst.extra_count == 3
                && inst.ops[0].is(ValueKind::Symbol)
                && self.c.program().memset_function(inst.ops[0].index)
                && !(inst.result != kNoId && self.uses[inst.result as usize] != 0)
            {
                let args = &b.operands[inst.extra_first as usize..];
                if let Some(at) = rooted(b, args[0])
                    && at.root.is(ValueKind::Slot)
                    && at.offset == 0
                    && args[1].is(ValueKind::Integer)
                    && args[2].is(ValueKind::Integer)
                {
                    let n = b.literals[args[2].index as usize];
                    if b.slots[at.root.index as usize].r#type.is_object()
                        && n.high == 0
                        && n.low != 0
                        && n.low == storage_bytes(b.slots[at.root.index as usize].r#type)
                    {
                        crate::compat::cpp_try!(vector::push(
                            &mut fills,
                            Fill {
                                slot: at.root.index,
                                inst: i,
                                byte: b.literals[args[1].index as usize].low as u8
                            }
                        ));
                    }
                }
            }
            i = inst.next;
        }
        if fills.is_empty() {
            return Ok(false);
        }
        let mut fill = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut fill, b.slots.len(), kNoId));
        let mut byte = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut byte, b.slots.len(), 0u8));
        let mut bad = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut bad, b.slots.len(), 0u8));
        let mut seen = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut seen, b.slots.len(), 0u8));
        for f in &fills {
            if fill[f.slot as usize] != kNoId {
                bad[f.slot as usize] = 1;
            }
            fill[f.slot as usize] = f.inst;
            byte[f.slot as usize] = f.byte;
        }
        let mut derived = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut derived, b.temps.len(), kNoId));
        let slot_of = |v: Value, derived: &[SlotId]| -> SlotId {
            if v.is(ValueKind::Slot) {
                return v.index;
            }
            if v.is(ValueKind::Temp) {
                derived[v.index as usize]
            } else {
                kNoId
            }
        };
        Self::trace_slot_addresses(b, &mut derived, slot_of);
        for bi in 0..b.layout.len() {
            let block = b.layout[bi];
            let mut i = b.blocks[block as usize].first;
            while i != kNoId {
                let inst = b.instructions[i as usize];
                let target = if inst.op == Opcode::Call && inst.extra_count == 3 {
                    slot_of(b.operands[inst.extra_first as usize], &derived)
                } else {
                    kNoId
                };
                if target != kNoId && fill[target as usize] == i {
                    seen[target as usize] = 1;
                }
                let mut position = 0u32;
                let Ok(()) = for_each_operand_const(
                    b,
                    &inst,
                    #[inline(always)]
                    |v| -> Result<(), Infallible> {
                        let at = position;
                        position = position.wrapping_add(1);
                        let slot = slot_of(*v, &derived);
                        if slot == kNoId || fill[slot as usize] == kNoId {
                            return Ok(());
                        }
                        if inst.result != kNoId && derived[inst.result as usize] != kNoId && at == 0
                        {
                            return Ok(());
                        }
                        if i == fill[slot as usize] && at == 3 {
                            return Ok(());
                        }
                        if inst.op == Opcode::Load
                            && at == 0
                            && inst.flags & IF_VOLATILE.0 == 0
                            && inst.r#type.is_integer()
                            && storage_bytes(inst.r#type) <= 8
                            && (block != entry || seen[slot as usize] != 0)
                        {
                            return Ok(());
                        }
                        bad[slot as usize] = 1;
                        Ok(())
                    },
                );
                i = inst.next;
            }
        }
        let mut any = false;
        for f in &fills {
            any = any || bad[f.slot as usize] == 0;
        }
        if !any {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::assign(&mut self.dead, b.instructions.len(), 0));
        for f in &fills {
            if bad[f.slot as usize] == 0 {
                self.dead[f.inst as usize] = 1;
            }
        }
        let mut changed = false;
        let mut loads_reused_delta = 0u64;
        let mut stores_removed_delta = 0u64;
        let loop_result: Result<(), BadAlloc> = {
            let symbol = self.c.symbol;
            let dead = &self.dead;
            let (program, body) = self.c.program_and_body_mut();
            let mut builder = crate::compat::cpp_try!(FunctionBuilder::on_program_and_body(
                program, body, symbol
            ));
            (|| -> Result<(), BadAlloc> {
                for bi in 0..builder.body_ref().layout.len() {
                    let block = builder.body_ref().layout[bi];
                    let mut prev = kNoId;
                    let mut i = builder.body_ref().blocks[block as usize].first;
                    while i != kNoId {
                        let inst = builder.body_ref().instructions[i as usize];
                        let next = inst.next;
                        if inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0 {
                            let slot = slot_of(inst.ops[0], &derived);
                            if slot != kNoId
                                && fill[slot as usize] != kNoId
                                && bad[slot as usize] == 0
                            {
                                let mut bits =
                                    u64::from(byte[slot as usize]).wrapping_mul(0x0101010101010101);
                                let width = storage_bytes(inst.r#type);
                                if width < 8 {
                                    bits &= (1u64 << (width * 8)) - 1;
                                }
                                // Publish opcode before the fallible literal demand,
                                // just as the original instruction reference does.
                                builder.body_mut().instructions[i as usize].op = Opcode::Copy;
                                let literal = crate::compat::cpp_try!(builder.integer(bits as i64));
                                let changed_inst = &mut builder.body_mut().instructions[i as usize];
                                changed_inst.ops[0] = literal;
                                changed_inst.ops[1] = Value::none();
                                changed_inst.ops[2] = Value::none();
                                changed_inst.flags = 0;
                                changed_inst.sub = 0;
                                changed_inst.extra_count = 0;
                                changed_inst.extra_first = 0;
                                changed_inst.immediate = 0;
                                loads_reused_delta = loads_reused_delta.wrapping_add(1);
                                changed = true;
                            }
                        }
                        if dead[i as usize] != 0 {
                            unlink_after(builder.body_mut(), block, prev, i);
                            stores_removed_delta = stores_removed_delta.wrapping_add(1);
                            changed = true;
                        } else {
                            prev = i;
                        }
                        i = next;
                    }
                }
                Ok(())
            })()
        };
        if loads_reused_delta != 0 {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.loads_reused =
                    self.c.stats.loads_reused.wrapping_add(loads_reused_delta);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.loads_reused.add_value(loads_reused_delta);
            }
        }
        if stores_removed_delta != 0 {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.stores_removed = self
                    .c
                    .stats
                    .stores_removed
                    .wrapping_add(stores_removed_delta);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.stores_removed.add_value(stores_removed_delta);
            }
        }
        crate::compat::cpp_try!(loop_result);
        Ok(changed)
    }

    fn trace_slot_addresses(
        b: &FunctionBody,
        derived: &mut [SlotId],
        slot_of: impl Fn(Value, &[SlotId]) -> SlotId,
    ) {
        for bi in 0..b.layout.len() {
            let block = b.layout[bi];
            let mut i = b.blocks[block as usize].first;
            while i != kNoId {
                let inst = b.instructions[i as usize];
                if inst.result != kNoId
                    && ((inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot))
                        || inst.op == Opcode::Index
                        || (inst.op == Opcode::Copy && inst.r#type.is_pointer()))
                {
                    derived[inst.result as usize] = slot_of(inst.ops[0], derived);
                }
                i = inst.next;
            }
        }
    }

    // Whether the body stores anything, and whether it copies a block.
    fn stores_and_copies(&self) -> (bool, bool) {
        let b = self.body();
        let (mut stores, mut copies) = (false, false);
        for &block in &b.layout {
            let mut i = b.blocks[block as usize].first;
            while let Some(inst) = b.instructions.get(i as usize) {
                stores = stores || inst.op == Opcode::Store;
                copies = copies || inst.op == Opcode::CopyObject;
                i = inst.next;
            }
            if stores && copies {
                break;
            }
        }
        (stores, copies)
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        // A run of loads and stores ends in a store, a slot is filled by a
        // store, a block copy or a call, and only a block copy is forwarded.
        let (stores, copies) = self.stores_and_copies();
        if !stores && !copies && self.body().slots.is_empty() {
            return Ok(false);
        }
        self.copies = copies;
        let arm = is_aarch64(self.c.program().target);
        crate::compat::cpp_try!(vector::insert_copy(
            &mut self.uses,
            crate::compat::cpp_try!(self.c.entry_uses(Some(&COALESCE_COPIES), true)),
        ));
        self.escaped = crate::compat::cpp_try!(escaped_slots(self.body(), false));
        crate::compat::cpp_try!(vector::assign(
            &mut self.dead,
            self.c.body.instructions.len(),
            0u8,
        ));
        assert!(
            self.uses.len() >= self.body().temps.len(),
            "one use count per temp"
        );
        let mut run = Vec::new();
        let mut group = Vec::new();
        let mut loads = Vec::new();
        // Separate locals retain C++ reverse construction destruction order.
        for bi in 0..self.body().layout.len() {
            let block = self.body().layout[bi];
            let first = self.body().blocks[block as usize].first;
            run.clear();
            let before = self.merges;
            let mut i = first;
            loop {
                let (inst_next, is_load) = {
                    let b = &*self.c.body;
                    let instructions = InstructionWindow::new(b);
                    let mut found = None;
                    while let Some(inst) = instructions.link(i) {
                        let next_i = inst.next;
                        if is_pure(inst) && inst.op != Opcode::Phi {
                            i = next_i;
                            continue;
                        }
                        if inst.op != Opcode::Load {
                            if run.is_empty() {
                                i = next_i;
                                continue;
                            }
                            found = Some((next_i, false));
                            break;
                        }
                        found = Some((next_i, true));
                        break;
                    }
                    match found {
                        Some(hit) => hit,
                        None => break,
                    }
                };
                if !is_load {
                    crate::compat::cpp_try!(self.flush(block, &mut run));
                    i = inst_next;
                    continue;
                }
                let b = &*self.c.body;
                let instructions = InstructionWindow::new(b);
                crate::compat::cpp_try!(vector::assign(&mut loads, 1, i));
                let mut next = inst_next;
                loop {
                    while let Some(next_inst) = instructions.link(next) {
                        if is_pure(next_inst) && next_inst.op != Opcode::Phi {
                            next = next_inst.next;
                        } else {
                            break;
                        }
                    }
                    let Some(next_inst) = instructions.link(next) else {
                        break;
                    };
                    if loads.len() == 4 || next_inst.op != Opcode::Load {
                        break;
                    }
                    crate::compat::cpp_try!(vector::push(&mut loads, next));
                    next = next_inst.next;
                }
                group.clear();
                for (k, load_entry) in loads.iter().enumerate() {
                    if k > 0 {
                        while let Some(next_inst) = instructions.link(next) {
                            if is_pure(next_inst) && next_inst.op != Opcode::Phi {
                                next = next_inst.next;
                            } else {
                                break;
                            }
                        }
                    }
                    let Some(load) = instructions.link(*load_entry) else {
                        break;
                    };
                    let store = instructions.link(next);
                    let mut pair = Pair::default();
                    let kind = load.r#type.kind();
                    let scalar = load.r#type.is_integer()
                        || load.r#type.is_pointer()
                        || (arm && matches!(kind, TypeKind::F32 | TypeKind::F64));
                    let ok = store.is_some_and(|store| {
                        if store.op == Opcode::Store
                            && (load.flags & IF_VOLATILE.0) == 0
                            && (store.flags & IF_VOLATILE.0) == 0
                            && store.r#type == load.r#type
                            && scalar
                            && store.ops[0].is(ValueKind::Temp)
                            && store.ops[0].index == load.result
                            && self.uses[load.result as usize] >= 1
                            && let Some(from) = rooted(b, load.ops[0])
                            && let Some(to) = rooted(b, store.ops[1])
                            && self.disjoint_rooted(&from, &to, storage_bytes(load.r#type))
                        {
                            pair.from = from;
                            pair.to = to;
                            true
                        } else {
                            false
                        }
                    });
                    if !ok {
                        break;
                    }
                    let store = store.unwrap();
                    pair.load = *load_entry;
                    pair.store = next;
                    pair.source = load.ops[0];
                    pair.destination = store.ops[1];
                    pair.bytes = storage_bytes(load.r#type);
                    crate::compat::cpp_try!(vector::push(&mut group, pair));
                    next = store.next;
                }
                if group.len() != loads.len() {
                    crate::compat::cpp_try!(self.flush(block, &mut run));
                    i = inst_next;
                    continue;
                }
                let mut safe = true;
                let mut later = 1;
                while later < group.len() && safe {
                    for earlier in 0..later {
                        if !self.disjoint_rooted(
                            &group[earlier].to,
                            &group[later].from,
                            group[earlier].bytes.max(group[later].bytes),
                        ) {
                            safe = false;
                            break;
                        }
                    }
                    later += 1;
                }
                if !safe {
                    crate::compat::cpp_try!(self.flush(block, &mut run));
                    i = inst_next;
                    continue;
                }
                for &pair in &group {
                    if let Some(last) = run.last().copied() {
                        let last: Pair = last;
                        let extends = last.bytes == pair.bytes
                            && last.from.root == pair.from.root
                            && last.to.root == pair.to.root
                            && pair.from.offset == last.from.offset.wrapping_add(last.bytes as i64)
                            && pair.to.offset == last.to.offset.wrapping_add(last.bytes as i64)
                            && pair.from.offset.wrapping_sub(run[0].from.offset)
                                == pair.to.offset.wrapping_sub(run[0].to.offset);
                        if !extends {
                            crate::compat::cpp_try!(self.flush(block, &mut run));
                        }
                    }
                    crate::compat::cpp_try!(vector::push(&mut run, pair));
                }
                let last_store = group.last().unwrap().store;
                i = self.body().instructions[last_store as usize].next;
            }
            crate::compat::cpp_try!(self.flush(block, &mut run));
            if self.merges == before {
                continue;
            }
            let b = &mut *self.c.body;
            let mut prev = kNoId;
            let mut i = b.blocks[block as usize].first;
            while i != kNoId {
                let next = b.instructions[i as usize].next;
                if (i as usize) < self.dead.len() && self.dead[i as usize] != 0 {
                    unlink_after(b, block, prev, i);
                } else {
                    prev = i;
                }
                i = next;
            }
        }
        self.forward_slot_values()
    }

    fn forward_slot_values(&mut self) -> Result<bool, BadAlloc> {
        if self.merges != 0 {
            crate::compat::cpp_try!(count_uses(&self.c.body, &mut self.uses));
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.slot_uses,
            self.c.body.slots.len(),
            0u32,
        ));
        // Forwarding starts from a block copy, one the body had or one the
        // runs above became, and reads the counts for the slot it fills.
        let copies = self.copies || self.merges != 0;
        if copies && !self.c.body.slots.is_empty() {
            self.count_slot_uses();
        }
        let mut forwarded = false;
        if copies {
            for bi in 0..self.body().layout.len() {
                let block = self.body().layout[bi];
                let changed = self.forward_copies(block);
                forwarded = crate::compat::cpp_try!(changed) || forwarded;
            }
            if self.shared_forwarded {
                forwarded = crate::compat::cpp_try!(self.remove_write_only_slots()) || forwarded;
            }
        }
        self.changed = forwarded || self.changed;
        if self.c.level >= 2 {
            if forwarded {
                crate::compat::cpp_try!(count_uses(&self.c.body, &mut self.uses));
            }
            self.changed = crate::compat::cpp_try!(self.zero_fill_slots()) || self.changed;
            self.changed = crate::compat::cpp_try!(self.constant_slots()) || self.changed;
            self.changed = crate::compat::cpp_try!(self.uniform_slots()) || self.changed;
            if copies {
                if self.changed {
                    crate::compat::cpp_try!(count_uses(&self.c.body, &mut self.uses));
                }
                self.changed =
                    crate::compat::cpp_try!(self.forward_sparse_copies()) || self.changed;
                if self.changed {
                    crate::compat::cpp_try!(count_uses(&self.c.body, &mut self.uses));
                }
                self.changed =
                    crate::compat::cpp_try!(self.split_disjoint_large_slots()) || self.changed;
            }
        }
        Ok(self.changed)
    }
    /// Deletes non-volatile writes into non-escaped slots that have no remaining
    /// read uses anywhere in the function (for instance staging slots whose
    /// `CopyObject` reads were all forwarded directly to the original source).
    fn remove_write_only_slots(&mut self) -> Result<bool, BadAlloc> {
        let slots = self.c.body.slots.len();
        if slots == 0 {
            return Ok(false);
        }
        let mut read = Vec::new();
        vector::assign(&mut read, slots, 0u8)?;
        let mut has_write = Vec::new();
        vector::assign(&mut has_write, slots, 0u8)?;
        // A read by an address whose slot is not found could be of any.
        let mut lost = false;
        let b = &*self.c.body;
        for &block in &b.layout {
            let mut i = b.blocks[block as usize].first;
            while i != kNoId {
                let inst = &b.instructions[i as usize];
                if !matches!(inst.op, Opcode::Addr | Opcode::Index)
                    && !(inst.op == Opcode::Copy && inst.r#type.is_pointer())
                {
                    let mut at = 0u32;
                    let Ok(()) = for_each_operand_const(b, inst, |v| -> Result<(), Infallible> {
                        let k = at;
                        at = at.wrapping_add(1);
                        let base = known_base(b, *v);
                        lost = lost || base.is_none();
                        if let Some(base) = base
                            && base.is(ValueKind::Slot)
                        {
                            let s = base.index as usize;
                            let write_dest = (inst.flags & IF_VOLATILE.0 == 0)
                                && ((inst.op == Opcode::Store && k == 1)
                                    || (inst.op == Opcode::CopyObject && k == 1)
                                    || (inst.op == Opcode::ZeroInit && k == 0));
                            if write_dest {
                                has_write[s] = 1;
                            } else {
                                read[s] = 1;
                            }
                        }
                        Ok(())
                    });
                }
                i = inst.next;
            }
        }
        let mut any_dead = false;
        for s in 0..slots {
            if self.escaped[s] == 0 && read[s] == 0 && has_write[s] != 0 {
                any_dead = true;
                break;
            }
        }
        if !any_dead || lost {
            return Ok(false);
        }
        let mut changed = false;
        for bi in 0..self.c.body.layout.len() {
            let block = self.c.body.layout[bi];
            let mut prev = kNoId;
            let mut i = self.c.body.blocks[block as usize].first;
            while i != kNoId {
                let next = self.c.body.instructions[i as usize].next;
                let dead = {
                    let b = &*self.c.body;
                    let inst = &b.instructions[i as usize];
                    if inst.flags & IF_VOLATILE.0 == 0 {
                        let dst = match inst.op {
                            Opcode::Store | Opcode::CopyObject => Some(inst.ops[1]),
                            Opcode::ZeroInit => Some(inst.ops[0]),
                            _ => None,
                        };
                        dst.and_then(|v| rooted(b, v)).is_some_and(|r| {
                            r.root.is(ValueKind::Slot)
                                && self.escaped[r.root.index as usize] == 0
                                && read[r.root.index as usize] == 0
                        })
                    } else {
                        false
                    }
                };
                if dead {
                    unlink_after(&mut self.c.body, block, prev, i);
                    stores_removed(self.c.stats);
                    changed = true;
                } else {
                    prev = i;
                }
                i = next;
            }
        }
        Ok(changed)
    }

    fn count_slot_uses(&mut self) {
        let b = &*self.c.body;
        let uses_vec = &self.uses;
        let slot_uses = &mut self.slot_uses;
        IndexSpace::with5(
            b.blocks.len(),
            b.instructions.len(),
            b.temps.len(),
            b.slots.len(),
            b.literals.len(),
            |blk_sp, inst_sp, temp_sp, slot_sp, lit_sp| {
                let blocks = blk_sp.slice(&b.blocks);
                let instructions = inst_sp.slice(&b.instructions);
                let temps = temp_sp.slice(&b.temps);
                let literals = lit_sp.slice(&b.literals);
                let uses = temp_sp.slice(uses_vec);
                let layout_d = blk_sp.validate_slice(&b.layout);
                let mut slot_uses_d = slot_sp.slice_mut(slot_uses);
                let param_count = b.parameter_count;
                for &block in layout_d {
                    let mut i = blocks[block].first;
                    while let Some(id) = inst_sp.next_link(i) {
                        let inst = &instructions[id];
                        if !((inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot))
                            || (is_pure(inst)
                                && temp_sp.next_link(inst.result).is_some_and(|r| uses[r] == 0)))
                        {
                            let Ok(()) = for_each_operand_const(
                                b,
                                inst,
                                #[inline(always)]
                                |v| -> Result<(), Infallible> {
                                    if let Some(r) = rooted_dense(
                                        (inst_sp, temp_sp, lit_sp),
                                        instructions,
                                        temps,
                                        literals,
                                        param_count,
                                        *v,
                                    ) && r.root.is(ValueKind::Slot)
                                    {
                                        let sid = slot_sp.expect(r.root.index);
                                        slot_uses_d[sid] = slot_uses_d[sid].wrapping_add(1);
                                    }
                                    Ok(())
                                },
                            );
                        }
                        i = inst.next;
                    }
                }
            },
        );
    }
}
impl Drop for CopyCoalescing<'_, '_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.pending));
        drop(mem::take(&mut self.dead));
        drop(mem::take(&mut self.escaped));
        drop(mem::take(&mut self.slot_uses));
        drop(mem::take(&mut self.uses));
    }
}
fn stores_removed(stats: &mut super::optimizer_h::OptimizerStats) {
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.stores_removed = stats.stores_removed.wrapping_add(1);
    }
    #[cfg(feature = "telemetry-off")]
    {
        stats.stores_removed.add_value(1);
    }
}
pub static COALESCE_COPIES: PassFunction = PassFunction {
    run: coalesce_copies,
};
pub fn coalesce_copies(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = CopyCoalescing::new(context);
    pass.run()
}

fn is_result_ptr(b: &FunctionBody, mut v: Value, result: Value) -> bool {
    for _ in 0..8 {
        if v == result {
            return true;
        }
        if !v.is(ValueKind::Temp)
            || v.index < b.parameter_count
            || b.temps[v.index as usize].def == kNoId
        {
            return false;
        }
        let d = b.instructions[b.temps[v.index as usize].def as usize];
        if d.op == Opcode::Copy && d.r#type.is_pointer() {
            v = d.ops[0];
        } else {
            return false;
        }
    }
    false
}

fn slot_of_ptr(b: &FunctionBody, mut v: Value) -> SlotId {
    for _ in 0..8 {
        if v.is(ValueKind::Slot) {
            return v.index;
        }
        if !v.is(ValueKind::Temp)
            || v.index < b.parameter_count
            || b.temps[v.index as usize].def == kNoId
        {
            return kNoId;
        }
        let d = b.instructions[b.temps[v.index as usize].def as usize];
        if d.op == Opcode::Addr && d.ops[0].is(ValueKind::Slot) {
            return d.ops[0].index;
        } else if d.op == Opcode::Copy && d.r#type.is_pointer() {
            v = d.ops[0];
        } else {
            return kNoId;
        }
    }
    kNoId
}

struct ReturnedCopies {
    slot: SlotId,
    copies: Vec<InstId>,
    copy_blocks: Vec<BlockId>,
    sub_copy_blocks: Vec<BlockId>,
    return_blocks: u32,
    copy_aligned: bool,
    deferred: bool,
}

/// Checks whether a return block contains a same-offset sub-copy from `slot` to
/// `result` (e.g. an `Err` arm copying only the error payload at the same offset)
/// whose preceding `result` stores are non-volatile and byte-disjoint from the
/// copied range, with no `slot` accesses between the first `result` store and
/// the sub-copy.
fn return_sub_copy(
    b: &FunctionBody,
    block: BlockId,
    slot: SlotId,
    slot_bytes: u64,
    result: Value,
) -> Option<InstId> {
    let last = b.blocks[block as usize].last;
    if last == kNoId || b.instructions[last as usize].op != Opcode::Return {
        return None;
    }
    let mut sub_copy = kNoId;
    let mut sub_range = (0u64, 0u64);
    let mut i = b.blocks[block as usize].first;
    while i != kNoId {
        let inst = &b.instructions[i as usize];
        if inst.op == Opcode::CopyObject
            && inst.flags & IF_VOLATILE.0 == 0
            && inst.immediate > 0
            && let Some(from) = rooted(b, inst.ops[0])
            && let Some(to) = rooted(b, inst.ops[1])
            && from.root.is(ValueKind::Slot)
            && from.root.index == slot
            && to.root == result
            && from.offset == to.offset
            && from.offset >= 0
            && (from.offset as u64)
                .checked_add(inst.immediate as u64)
                .is_some_and(|end| end <= slot_bytes)
        {
            if sub_copy != kNoId {
                return None;
            }
            sub_copy = i;
            sub_range = (
                from.offset as u64,
                from.offset as u64 + inst.immediate as u64,
            );
        }
        i = inst.next;
    }
    if sub_copy == kNoId {
        return None;
    }
    let mut saw_result = false;
    let mut i = b.blocks[block as usize].first;
    while i != sub_copy {
        let inst = &b.instructions[i as usize];
        if !matches!(inst.op, Opcode::Addr | Opcode::Index)
            && !(inst.op == Opcode::Copy && inst.r#type.is_pointer())
        {
            // Also at an index that only the program knows.
            let (mut touches_slot, mut touches_result, mut lost) = (false, false, false);
            let Ok(()) = for_each_operand_const(b, inst, |v| -> Result<(), Infallible> {
                let base = known_base(b, *v);
                lost = lost || base.is_none();
                touches_slot = touches_slot || base == Some(Value::slot(slot));
                touches_result = touches_result || base == Some(result);
                Ok(())
            });
            if lost || saw_result && touches_slot {
                return None;
            }
            if touches_result {
                saw_result = true;
                let write = match inst.op {
                    Opcode::Store if inst.flags & IF_VOLATILE.0 == 0 => {
                        rooted(b, inst.ops[1]).map(|r| (r.offset, storage_bytes(inst.r#type)))
                    }
                    Opcode::ZeroInit if inst.flags & IF_VOLATILE.0 == 0 => {
                        rooted(b, inst.ops[0]).map(|r| (r.offset, inst.immediate as u64))
                    }
                    _ => None,
                };
                let (off, len) = write?;
                if off < 0 {
                    return None;
                }
                let start = off as u64;
                let end = start.checked_add(len)?;
                if start < sub_range.1 && sub_range.0 < end {
                    return None;
                }
            }
        }
        i = inst.next;
    }
    Some(sub_copy)
}

fn returned_slot_copies(
    b: &FunctionBody,
    result: Value,
    allow_deferred: bool,
) -> Result<ReturnedCopies, BadAlloc> {
    let mut slot = kNoId;
    let mut copies = Vec::new();
    let mut copy_blocks = Vec::new();
    let mut sub_copy_blocks = Vec::new();
    let mut return_blocks = 0u32;
    let mut copy_aligned = true;
    for &block in &b.layout {
        let last = b.blocks[block as usize].last;
        if last == kNoId || b.instructions[last as usize].op != Opcode::Return {
            continue;
        }
        return_blocks = return_blocks.wrapping_add(1);
        let prev = previous_in_block(b, block, last);
        if prev == kNoId {
            continue;
        }
        let copy = b.instructions[prev as usize];
        if copy.op != Opcode::CopyObject || !is_result_ptr(b, copy.ops[1], result) {
            continue;
        }
        let s = slot_of_ptr(b, copy.ops[0]);
        if s == kNoId
            || storage_bytes(b.slots[s as usize].r#type) != copy.immediate as u64
            || (slot != kNoId && s != slot)
        {
            continue;
        }
        if copy.sub < b.slots[s as usize].r#type.align_log2() as u8 {
            copy_aligned = false;
        }
        slot = s;
        crate::compat::cpp_try!(vector::push(&mut copies, prev));
        crate::compat::cpp_try!(vector::push(&mut copy_blocks, block));
    }
    if slot != kNoId || !allow_deferred {
        if slot != kNoId && allow_deferred && (copies.len() as u32) < return_blocks {
            let slot_bytes = storage_bytes(b.slots[slot as usize].r#type);
            for &block in &b.layout {
                if !copy_blocks.contains(&block)
                    && let Some(sub) = return_sub_copy(b, block, slot, slot_bytes, result)
                {
                    crate::compat::cpp_try!(vector::push(&mut copies, sub));
                    crate::compat::cpp_try!(vector::push(&mut copy_blocks, block));
                    crate::compat::cpp_try!(vector::push(&mut sub_copy_blocks, block));
                }
            }
            if !sub_copy_blocks.is_empty() {
                return Ok(ReturnedCopies {
                    slot,
                    copies,
                    copy_blocks,
                    sub_copy_blocks,
                    return_blocks,
                    copy_aligned,
                    deferred: true,
                });
            }
        }
        return Ok(ReturnedCopies {
            slot,
            copies,
            copy_blocks,
            sub_copy_blocks,
            return_blocks,
            copy_aligned,
            deferred: false,
        });
    }
    // At -O3, a move into the exclusive return slot may be followed by
    // destructor cleanups of unrelated locals or field updates before return.
    for &block in &b.layout {
        let mut i = b.blocks[block as usize].first;
        while i != kNoId {
            let inst = b.instructions[i as usize];
            if inst.op == Opcode::CopyObject && is_result_ptr(b, inst.ops[1], result) {
                let s = slot_of_ptr(b, inst.ops[0]);
                if s == kNoId
                    || storage_bytes(b.slots[s as usize].r#type) != inst.immediate as u64
                    || (slot != kNoId && s != slot)
                {
                    return Ok(ReturnedCopies {
                        slot: kNoId,
                        copies,
                        copy_blocks,
                        sub_copy_blocks,
                        return_blocks,
                        copy_aligned: false,
                        deferred: true,
                    });
                }
                if inst.sub < b.slots[s as usize].r#type.align_log2() as u8 {
                    copy_aligned = false;
                }
                slot = s;
                crate::compat::cpp_try!(vector::push(&mut copies, i));
                crate::compat::cpp_try!(vector::push(&mut copy_blocks, block));
            }
            i = inst.next;
        }
    }
    if slot != kNoId {
        let slot_bytes = storage_bytes(b.slots[slot as usize].r#type);
        for &block in &b.layout {
            if !copy_blocks.contains(&block)
                && let Some(sub) = return_sub_copy(b, block, slot, slot_bytes, result)
            {
                crate::compat::cpp_try!(vector::push(&mut copies, sub));
                crate::compat::cpp_try!(vector::push(&mut copy_blocks, block));
                crate::compat::cpp_try!(vector::push(&mut sub_copy_blocks, block));
            }
        }
    }
    Ok(ReturnedCopies {
        slot,
        copies,
        copy_blocks,
        sub_copy_blocks,
        return_blocks,
        copy_aligned,
        deferred: true,
    })
}

fn deferred_copies_valid(
    context: &mut FunctionContext,
    slot: SlotId,
    of_slot: &[u8],
    copy_info: (&[InstId], &[BlockId]),
    slot_used: &[u8],
    bounds: (&[u32], &[u32]),
) -> Result<bool, BadAlloc> {
    let (copies, copy_blocks) = copy_info;
    let (first_result, last_slot) = bounds;
    use super::eh_regions_cpp::{collect_eh_stacks, step_eh_stack};
    context.ensure_cfg_light()?;
    let program = context.program();
    let b = &*context.body;
    let Some(eh) = collect_eh_stacks(program, b, &context.cfg)? else {
        return Ok(false);
    };
    let has_eh = !eh.entry.is_empty();
    let succ_first = context.cfg.succ.offsets();
    let succ_targets = context.cfg.succ.targets();
    // 1. Every path from entry to any normal Return must pass through `copies`.
    let mut visited = Vec::new();
    let mut work = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut visited, b.blocks.len(), 0u8));
    let root = b.layout[0];
    visited[root as usize] = 1;
    crate::compat::cpp_try!(vector::push(&mut work, root));
    while let Some(blk) = work.pop() {
        let mut stack = if has_eh { eh.entry[blk as usize] } else { 0 };
        let mut covered = false;
        let mut i = b.blocks[blk as usize].first;
        while i != kNoId {
            if copies.contains(&i) {
                covered = true;
                break;
            }
            let inst = &b.instructions[i as usize];
            if inst.op == Opcode::Return {
                // A return block that writes the exclusive result directly after
                // its last read of `slot` (e.g. an Err return arm) is valid once
                // `slot` is unified with `result`.
                let direct_return = first_result[blk as usize] != u32::MAX
                    && (slot_used[blk as usize] == 0
                        || last_slot[blk as usize] <= first_result[blk as usize]);
                if !direct_return {
                    return Ok(false);
                }
                covered = true;
                break;
            }
            if has_eh && stack != kNoId {
                stack = step_eh_stack(&eh.nodes, stack, inst);
                if may_unwind(program, inst) {
                    let mut k = stack;
                    while k != 0 {
                        let node = eh.nodes[k as usize];
                        if !node.inside && node.is_try && visited[node.handler as usize] == 0 {
                            visited[node.handler as usize] = 1;
                            crate::compat::cpp_try!(vector::push(&mut work, node.handler));
                        }
                        k = node.parent;
                    }
                }
            }
            i = inst.next;
        }
        if !covered {
            for &s in &succ_targets
                [succ_first[blk as usize] as usize..succ_first[blk as usize + 1] as usize]
            {
                if visited[s as usize] == 0 {
                    visited[s as usize] = 1;
                    crate::compat::cpp_try!(vector::push(&mut work, s));
                }
            }
        }
    }
    // 2. Neither normal paths nor active EH handlers after any copy may touch `slot`.
    let is_slot = |v: Value| {
        (v.is(ValueKind::Slot) && v.index == slot)
            || (v.is(ValueKind::Temp) && of_slot[v.index as usize] != 0)
    };
    visited.fill(0);
    work.clear();
    for (&copy_id, &block) in copies.iter().zip(copy_blocks.iter()) {
        let mut stack = if has_eh { eh.entry[block as usize] } else { 0 };
        if has_eh && stack != kNoId {
            let mut j = b.blocks[block as usize].first;
            while j != kNoId && j != copy_id {
                stack = step_eh_stack(&eh.nodes, stack, &b.instructions[j as usize]);
                j = b.instructions[j as usize].next;
            }
        }
        let mut i = b.instructions[copy_id as usize].next;
        while i != kNoId {
            let inst = &b.instructions[i as usize];
            let mut hit = false;
            let Ok(()) = for_each_operand_const(b, inst, |v| -> Result<(), Infallible> {
                hit = hit || is_slot(*v);
                Ok(())
            });
            if hit {
                return Ok(false);
            }
            if has_eh && stack != kNoId {
                stack = step_eh_stack(&eh.nodes, stack, inst);
                if may_unwind(program, inst) {
                    let mut k = stack;
                    while k != 0 {
                        let node = eh.nodes[k as usize];
                        if !node.inside && visited[node.handler as usize] == 0 {
                            visited[node.handler as usize] = 1;
                            crate::compat::cpp_try!(vector::push(&mut work, node.handler));
                        }
                        k = node.parent;
                    }
                }
            }
            i = inst.next;
        }
        for &s in &succ_targets
            [succ_first[block as usize] as usize..succ_first[block as usize + 1] as usize]
        {
            if visited[s as usize] == 0 {
                visited[s as usize] = 1;
                crate::compat::cpp_try!(vector::push(&mut work, s));
            }
        }
    }
    while let Some(blk) = work.pop() {
        if slot_used[blk as usize] != 0 || copy_blocks.contains(&blk) {
            return Ok(false);
        }
        for &s in
            &succ_targets[succ_first[blk as usize] as usize..succ_first[blk as usize + 1] as usize]
        {
            if visited[s as usize] == 0 {
                visited[s as usize] = 1;
                crate::compat::cpp_try!(vector::push(&mut work, s));
            }
        }
        if has_eh {
            let mut stack = eh.entry[blk as usize];
            if stack != kNoId {
                let mut i = b.blocks[blk as usize].first;
                while i != kNoId {
                    let inst = &b.instructions[i as usize];
                    stack = step_eh_stack(&eh.nodes, stack, inst);
                    if may_unwind(program, inst) {
                        let mut k = stack;
                        while k != 0 {
                            let node = eh.nodes[k as usize];
                            if !node.inside && visited[node.handler as usize] == 0 {
                                visited[node.handler as usize] = 1;
                                crate::compat::cpp_try!(vector::push(&mut work, node.handler));
                            }
                            k = node.parent;
                        }
                    }
                    i = inst.next;
                }
            }
        }
    }
    Ok(true)
}

fn rewrite_returned_slot(b: &mut FunctionBody, slot: SlotId, result: Value, copies: &[InstId]) {
    for bi in 0..b.layout.len() {
        let block = b.layout[bi];
        let mut i = b.blocks[block as usize].first;
        let mut prev = kNoId;
        while i != kNoId {
            let next = b.instructions[i as usize].next;
            if copies.contains(&i) {
                unlink_after(b, block, prev, i);
                i = next;
                continue;
            }
            let inst = &mut b.instructions[i as usize];
            if !(inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot)) {
                let Ok(()) = for_each_operand_mut(
                    &mut b.operands,
                    inst,
                    #[inline(always)]
                    |v| -> Result<(), Infallible> {
                        if v.is(ValueKind::Slot) && v.index == slot {
                            *v = result;
                        }
                        Ok(())
                    },
                );
            }
            if inst.op == Opcode::Addr
                && inst.ops[0].is(ValueKind::Slot)
                && inst.ops[0].index == slot
            {
                inst.op = Opcode::Copy;
                inst.ops[0] = result;
            }
            prev = i;
            i = next;
        }
    }
}

pub fn name_returned_slot(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    name_returned_slot_with(context, false)
}

pub fn name_returned_slot_o3(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    name_returned_slot_with(context, true)
}

fn returned_slot_blocks_valid(
    b: &FunctionBody,
    copy_blocks: &[BlockId],
    first_result: &[u32],
    last_slot: &[u32],
    slot_used: &[u8],
    deferred: bool,
    call_non_sret_slot: bool,
) -> bool {
    for &block in &b.layout {
        if first_result[block as usize] == u32::MAX {
            continue;
        }
        if deferred && copy_blocks.contains(&block) && !call_non_sret_slot {
            continue;
        }
        if call_non_sret_slot {
            return false;
        }
        let last = b.blocks[block as usize].last;
        if last == kNoId
            || b.instructions[last as usize].op != Opcode::Return
            || (slot_used[block as usize] != 0
                && last_slot[block as usize] > first_result[block as usize])
        {
            return false;
        }
    }
    true
}

fn name_returned_slot_with(context: &mut FunctionContext, o3: bool) -> Result<bool, BadAlloc> {
    let program = context.program();
    let b = &*context.body;
    let function = &program.functions[program.symbols[context.symbol as usize].detail as usize];
    let sig = &program.signatures[function.signature as usize];
    let first = sig.first_parameter as usize;
    let mut ret = kNoId;
    let mut p = 0u32;
    while p < sig.parameter_count && p < b.parameter_count {
        if program.parameters[first + p as usize].metadata.pass
            == super::ir_symbol_model_h::PPM_INDIRECT_RESULT
        {
            ret = p;
        }
        p = p.wrapping_add(1);
    }
    if ret == kNoId {
        return Ok(false);
    }
    let result = Value::temp(ret);
    let allow_deferred = o3 && exclusive_result_bytes(program, context.symbol) > 0;
    let ReturnedCopies {
        slot,
        copies,
        copy_blocks,
        sub_copy_blocks,
        return_blocks,
        copy_aligned,
        deferred,
    } = returned_slot_copies(b, result, allow_deferred)?;
    if slot == kNoId {
        return Ok(false);
    }
    let slot_bytes = storage_bytes(b.slots[slot as usize].r#type);
    let exclusive_ok =
        o3 && copy_aligned && exclusive_result_bytes(program, context.symbol) == slot_bytes;
    let exclusive_full = exclusive_ok && (deferred || (copies.len() as u32) == return_blocks);
    if deferred && !exclusive_ok {
        return Ok(false);
    }
    let mut of_slot = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut of_slot, b.temps.len(), 0u8));
    let mut of_result = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut of_result, b.temps.len(), 0u8));
    of_result[ret as usize] = 1;
    for bi in 0..b.layout.len() {
        let block = b.layout[bi];
        let mut i = b.blocks[block as usize].first;
        while i != kNoId {
            let inst = b.instructions[i as usize];
            if inst.result != kNoId {
                if inst.op == Opcode::Addr
                    && inst.ops[0].is(ValueKind::Slot)
                    && inst.ops[0].index == slot
                {
                    of_slot[inst.result as usize] = 1;
                } else if (inst.op == Opcode::Index
                    || (inst.op == Opcode::Copy && inst.r#type.is_pointer()))
                    && inst.ops[0].is(ValueKind::Temp)
                {
                    of_slot[inst.result as usize] = of_slot[inst.ops[0].index as usize];
                    of_result[inst.result as usize] = of_result[inst.ops[0].index as usize];
                }
            }
            i = b.instructions[i as usize].next;
        }
    }
    let is_slot = {
        #[inline(always)]
        |v: Value| {
            (v.is(ValueKind::Slot) && v.index == slot)
                || (v.is(ValueKind::Temp) && of_slot[v.index as usize] != 0)
        }
    };
    let is_result = {
        #[inline(always)]
        |v: Value| v.is(ValueKind::Temp) && of_result[v.index as usize] != 0
    };
    let mut first_result = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut first_result, b.blocks.len(), u32::MAX,));
    let mut last_slot = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut last_slot, b.blocks.len(), 0u32));
    let mut slot_used = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut slot_used, b.blocks.len(), 0u8));
    let mut call_non_sret_slot = false;
    let mut escaped_slot_call = false;
    for bi in 0..b.layout.len() {
        let block = b.layout[bi];
        let mut position = 0u32;
        let mut i = b.blocks[block as usize].first;
        while i != kNoId {
            let inst = b.instructions[i as usize];
            let copy = copies.contains(&i);
            // The final copy overwrites any earlier result stores. Naming
            // the slot as the result would make those stores visible and
            // let earlier reads see bytes still private to the slot.
            // A validated same-offset sub-copy block only has disjoint result
            // writes before the sub-copy.
            if copy && first_result[block as usize] != u32::MAX && !sub_copy_blocks.contains(&block)
            {
                return Ok(false);
            }
            let (mut ok, mut uses_slot, mut uses_result) = (true, false, false);
            let callee = if inst.op == Opcode::Call {
                program
                    .call_signature(&inst)
                    .filter(|sig| !program.parameter_address_is_null(sig))
            } else {
                None
            };
            let mut at = 0u32;
            let Ok(()) = for_each_operand_const(
                b,
                &inst,
                #[inline(always)]
                |v| -> Result<(), Infallible> {
                    let k = at;
                    at = at.wrapping_add(1);
                    let s = is_slot(*v);
                    let r = is_result(*v);
                    if !s && !r {
                        return Ok(());
                    }
                    uses_slot = uses_slot || s;
                    uses_result = uses_result || r;
                    let address = match inst.op {
                        Opcode::Load => k == 0,
                        Opcode::Store => k == 1,
                        Opcode::CopyObject => k == 0 || k == 1,
                        Opcode::ZeroInit => k == 0,
                        Opcode::Index | Opcode::Copy
                            if k == 0 && (inst.op == Opcode::Index || inst.r#type.is_pointer()) =>
                        {
                            // Reject an alias missed by the layout-order walk when
                            // its defining block follows its use in the layout.
                            inst.result != kNoId
                                && (!s || of_slot[inst.result as usize] != 0)
                                && (!r || of_result[inst.result as usize] != 0)
                        }
                        Opcode::Addr => true,
                        Opcode::Call if k >= 3 => {
                            let argument = k - 3;
                            let indirect = callee.is_some_and(|signature| {
                                argument < signature.parameter_count
                                    && program.parameters
                                        [signature.first_parameter as usize + argument as usize]
                                        .metadata
                                        .pass
                                        == super::ir_symbol_model_h::PPM_INDIRECT_RESULT
                            });
                            // A builtin may return its first argument or a pointer
                            // into it. The slot walk does not follow call results.
                            let unkept = unkept_argument(program, &inst, argument)
                                || (argument == 0
                                    && inst.result == kNoId
                                    && alias_arg0_builtin(program, &inst).is_some());
                            if indirect {
                                if deferred && !unkept {
                                    escaped_slot_call = true;
                                }
                                true
                            } else if exclusive_full && s && !r {
                                call_non_sret_slot = true;
                                if !unkept {
                                    escaped_slot_call = true;
                                }
                                true
                            } else {
                                false
                            }
                        }
                        _ => false,
                    };
                    ok = ok && address;
                    Ok(())
                },
            );
            if !ok {
                return Ok(false);
            }
            if uses_result
                && !copy
                && !(inst.op == Opcode::Copy && inst.r#type.is_pointer())
                && first_result[block as usize] == u32::MAX
            {
                first_result[block as usize] = position;
            }
            if uses_slot && !copy {
                slot_used[block as usize] = 1;
                last_slot[block as usize] = position;
            }
            i = b.instructions[i as usize].next;
            position = position.wrapping_add(1);
        }
    }
    if escaped_slot_call {
        return Ok(false);
    }
    if !returned_slot_blocks_valid(
        b,
        &copy_blocks,
        &first_result,
        &last_slot,
        &slot_used,
        deferred,
        call_non_sret_slot,
    ) {
        return Ok(false);
    }
    if deferred
        && !deferred_copies_valid(
            context,
            slot,
            &of_slot,
            (&copies, &copy_blocks),
            &slot_used,
            (&first_result, &last_slot),
        )?
    {
        return Ok(false);
    }
    rewrite_returned_slot(&mut context.body, slot, result, &copies);
    Ok(true)
}

#[path = "copy_coalescing/result_copies.rs"]
mod result_copies;
pub(super) use result_copies::{FORWARD_RESULTS, initializes_result};

#[path = "copy_coalescing/result_edges.rs"]
mod result_edges;
pub(super) use result_edges::SPLIT_RESULT_STORES;

#[path = "copy_coalescing/entry_copy.rs"]
mod entry_copy;
pub(super) use entry_copy::FORWARD_ENTRY_COPY;

#[path = "copy_coalescing/originals.rs"]
mod originals;
pub(super) use originals::READ_ORIGINALS;

#[path = "copy_coalescing/sparse.rs"]
mod sparse;

#[path = "copy_coalescing/large_split.rs"]
mod large_split;
