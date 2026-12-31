//! Program preparation passes that normalize bodies before optimization.
use super::super::lowir_builder_cpp::make_instruction;
use super::super::lowir_local_kinds_h::SlotKind;
use super::super::value_reads_cpp;
use super::super::word_offsets;
use super::*;

pub fn materialize_call_arguments(
    program: &Program,
    body: &mut FunctionBody,
    b: BlockId,
    prev: &mut InstId,
    call_id: InstId,
) -> Result<(), BadAlloc> {
    // call_boundary(...) == nullptr, through its reference form.
    let Some(sig) = program.call_signature(&body.instructions[call_id as usize]) else {
        return Ok(());
    };
    // params[k], read where k < sig.parameter_count: the source's
    // parameters_of(*sig) + k.
    let first_parameter = sig.first_parameter as usize;
    for k in 0u32.. {
        let call_inst = &body.instructions[call_id as usize];
        if k >= call_inst.extra_count {
            break;
        }
        let v = body.operands[call_inst.extra_first.wrapping_add(k) as usize];
        if v.is(ValueKind::Slot)
            && !body.slots[v.index as usize].r#type.is_object()
            && (k >= sig.parameter_count
                || program.parameters[first_parameter + k as usize]
                    .metadata
                    .pass
                    == PPM_DIRECT)
        {
            let r#type = body.slots[v.index as usize].r#type;
            let location = body.instructions[call_id as usize].location;
            let loaded =
                value_reads_cpp::materialize_slot_read(body, b, prev, v, r#type, location)?;
            let operand = body.instructions[call_id as usize]
                .extra_first
                .wrapping_add(k) as usize;
            body.operands[operand] = loaded;
            continue;
        }
        if k >= sig.parameter_count
            || program.parameters[first_parameter + k as usize]
                .metadata
                .pass
                == PPM_DIRECT
            || !v.is(ValueKind::Temp)
        {
            continue;
        }
        let r#type = body.temps[v.index as usize].r#type;
        if r#type.is_pointer() || r#type.is_object() {
            continue;
        }
        let location = body.instructions[call_id as usize].location;
        let slot = body.slots.len() as SlotId;
        crate::compat::cpp_try!(vector::push(
            &mut body.slots,
            Slot {
                name: 0,
                kind: SlotKind::Refarg,
                index: 0,
                reserved: 0,
                r#type,
            },
        ));
        let mut addr = make_instruction(Opcode::Addr, body.pointer_type());
        addr.ops[0] = Value::slot(slot);
        addr.location = location;
        let a = crate::compat::cpp_try!(append_instruction(body, addr));
        body.instructions[a as usize].result =
            crate::compat::cpp_try!(append_temp(body, body.pointer_type(), a));
        insert_after(body, b, *prev, a);
        let mut store = make_instruction(Opcode::Store, r#type);
        store.ops[0] = v;
        store.ops[1] = Value::temp(body.instructions[a as usize].result);
        store.location = location;
        let st = crate::compat::cpp_try!(append_instruction(body, store));
        insert_after(body, b, a, st);
        *prev = st;
        let operand = body.instructions[call_id as usize]
            .extra_first
            .wrapping_add(k) as usize;
        body.operands[operand] = Value::temp(body.instructions[a as usize].result);
    }
    Ok(())
}

pub fn materialize_storage_arguments(
    program: &Program,
    body: &mut FunctionBody,
) -> Result<(), BadAlloc> {
    // layout is not mutated by the materializations, which only append
    // instructions and relink them. An instruction that needs no
    // materialization is read in place, and the in-place view is renewed
    // after every step that may append or relink.
    for k in 0..body.layout.len() {
        let b = body.layout[k];
        let mut i = body.blocks[b as usize].first;
        let mut prev = kNoId;
        let mut instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
        loop {
            // One test both ends the chain and bounds the record.
            let Some(inst) = instructions.get(i as usize) else {
                assert!(i == kNoId, "invalid instruction link");
                break;
            };
            if inst.op == Opcode::Asm {
                let count = body.instructions[i as usize].extra_count;
                let first = body.instructions[i as usize].extra_first;
                for k in 0..count {
                    let value = body.operands[first.wrapping_add(k) as usize];
                    if value.is(ValueKind::Slot) {
                        let r#type = body.slots[value.index as usize].r#type;
                        let location = body.instructions[i as usize].location;
                        let loaded = value_reads_cpp::materialize_slot_read(
                            body, b, &mut prev, value, r#type, location,
                        )?;
                        body.operands[first.wrapping_add(k) as usize] = loaded;
                    }
                }
            } else if inst.op == Opcode::Call {
                crate::compat::cpp_try!(
                    materialize_call_arguments(program, body, b, &mut prev, i,)
                );
            } else if inst.ops[0].is(ValueKind::Slot)
                || inst.ops[1].is(ValueKind::Slot)
                || inst.ops[2].is(ValueKind::Slot)
            {
                value_reads_cpp::materialize_slot_values(body, b, &mut prev, i)?;
            } else {
                prev = i;
                i = inst.next;
                continue;
            }
            instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
            prev = i;
            i = body.instructions[i as usize].next;
        }
    }
    Ok(())
}

pub(super) fn materialize_storage_arguments_program(
    program: &mut Program,
    threads: Threads,
) -> Result<(), BadAlloc> {
    let live: Vec<usize> = (0..program.functions.len())
        .filter(|&k| !program.functions[k].body.is_null())
        .collect();
    let par_threads = threads.for_load(live.len(), 256);
    if par_threads == Threads::ONE {
        for &k in &live {
            struct RestoreBody<'p> {
                program: &'p mut Program,
                detail: usize,
                owner: NullableOwned<FunctionBody>,
            }
            impl Drop for RestoreBody<'_> {
                fn drop(&mut self) {
                    self.program.functions[self.detail].body = std::mem::take(&mut self.owner);
                }
            }
            let owner = std::mem::take(&mut program.functions[k].body);
            let mut guard = RestoreBody {
                program,
                detail: k,
                owner,
            };
            let body = guard.owner.get_mut().expect("live function body");
            crate::compat::cpp_try!(materialize_storage_arguments(guard.program, body));
        }
        return Ok(());
    }
    let bodies: Vec<std::sync::Mutex<NullableOwned<FunctionBody>>> = live
        .iter()
        .map(|&k| std::sync::Mutex::new(std::mem::take(&mut program.functions[k].body)))
        .collect();
    let p: &Program = program;
    let res = map_each(par_threads, live.len(), |idx| {
        let mut guard = bodies[idx]
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let body = guard.get_mut().expect("live function body");
        materialize_storage_arguments(p, body)
    });
    for (&k, slot) in live.iter().zip(bodies) {
        program.functions[k].body = slot
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
    res.map(|_| ())
}

pub(super) fn normalize_word_offsets(
    program: &mut Program,
    threads: Threads,
) -> Result<(), BadAlloc> {
    let live: Vec<usize> = (0..program.functions.len())
        .filter(|&k| !program.functions[k].body.is_null())
        .collect();
    let offset_threads = threads.for_load(live.len(), 256);
    if offset_threads == Threads::ONE {
        for &k in &live {
            let body = program.functions[k].body.get_mut().expect("live body");
            word_offsets::sign_offsets(body)?;
            word_offsets::shorten_offsets(body)?;
        }
        return Ok(());
    }
    let bodies: Vec<std::sync::Mutex<NullableOwned<FunctionBody>>> = live
        .iter()
        .map(|&k| std::sync::Mutex::new(std::mem::take(&mut program.functions[k].body)))
        .collect();
    let res = map_each(offset_threads, live.len(), |idx| {
        let mut guard = bodies[idx]
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let body = guard.get_mut().expect("live body");
        word_offsets::sign_offsets(body)?;
        word_offsets::shorten_offsets(body)
    });
    for (&k, slot) in live.iter().zip(bodies) {
        program.functions[k].body = slot
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
    res.map(|_| ())
}
