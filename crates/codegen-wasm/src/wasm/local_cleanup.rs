use super::{
    machine_model_h::{Call, Control, MayThrow, WriteGlobal, WriteMemory},
    wasm_control_cleanup::tidy_control,
    wasm_local_constants::drop_held_constants,
    wasm_local_lifetimes_h::reuse_locals,
    wasm_mir_h::{Function, Instruction, Op, effects},
    wasm_module_h::Module,
    wasm_operand_stack::{keep_on_stack, stack_effect},
};
use crate::compat::{BadAlloc, vector};

fn local_operation(op: Op) -> bool {
    op == Op::LocalGet || op == Op::LocalSet || op == Op::LocalTee
}

fn count_reads(function: &Function, reads: &mut Vec<u32>) -> Result<(), BadAlloc> {
    vector::assign(reads, function.locals.len(), 0)?;
    for inst in &function.instructions {
        if inst.op == Op::LocalGet {
            let read = &mut reads[function.operands[inst.operands.first as usize] as usize];
            *read = read.wrapping_add(1);
        }
    }
    Ok(())
}

fn value_inputs(op: Op) -> i32 {
    let code = op.0;
    if op == Op::LocalGet || op == Op::I32Const || op == Op::I64Const {
        return 0;
    }
    if op == Op::I32Eqz
        || op == Op::I64Eqz
        || (0x67..=0x69).contains(&code)
        || (0x79..=0x7b).contains(&code)
        || op == Op::I32WrapI64
        || op == Op::I64ExtendI32S
        || op == Op::I64ExtendI32U
        || (0xc0..=0xc4).contains(&code)
    {
        return 1;
    }
    if (0x46..=0x4f).contains(&code)
        || (0x51..=0x5a).contains(&code)
        || (0x6a..=0x6c).contains(&code)
        || (0x71..=0x78).contains(&code)
        || (0x7c..=0x7e).contains(&code)
        || (0x83..=0x8a).contains(&code)
    {
        return 2;
    }
    -1
}

fn unread_value(function: &Function, end: usize, reads: &mut [u32], stored: &mut bool) -> usize {
    let mut need = 1usize;
    let mut at = end;
    *stored = false;
    while need != 0 && at != 0 && !*stored {
        let op = function.instructions[at - 1].op;
        *stored = op == Op::LocalTee && need == 1 && at != end;
        if *stored {
            break;
        }
        let inputs = value_inputs(op);
        if inputs < 0 {
            return end;
        }
        need = need.wrapping_add(inputs as usize);
        need -= 1;
        at -= 1;
    }
    if need != 0 && !*stored {
        return end;
    }
    for i in at..end {
        let inst = &function.instructions[i];
        let first = inst.operands.first as usize;
        if inst.op == Op::LocalGet {
            let read = &mut reads[function.operands[first] as usize];
            *read = read.wrapping_sub(1);
        }
    }
    at
}

/// How far back a read looks for the value it wants.
const kSinkWindow: usize = 24;

/// What the instructions between a store and its read do.
#[derive(Default)]
struct Between {
    effects: u16,
    /// A branch may leave between them, or a region begins.
    crosses: bool,
}

/// What others can see of an instruction besides its result.
const kWrites: u16 = WriteMemory | WriteGlobal | Call | MayThrow;

/// The last store of `local` before `end`, if control gets from there to
/// `end` only straight on.
fn store_before(
    function: &Function,
    local: u64,
    end: usize,
    limit: usize,
) -> Option<(usize, Between)> {
    let mut between = Between::default();
    for i in (limit..end).rev() {
        let inst = &function.instructions[i];
        if local_operation(inst.op) {
            if function.operands[inst.operands.first as usize] == local {
                return (inst.op == Op::LocalSet).then_some((i, between));
            }
            continue;
        }
        let own = effects(inst.op);
        if own & Control != 0 {
            if inst.op != Op::Block && inst.op != Op::BrIf && inst.op != Op::If {
                return None;
            }
            between.crosses = true;
        } else if inst.op == Op::Unreachable {
            return None;
        }
        between.effects |= own & !Control;
    }
    None
}

/// Whether an instruction of `begin..end` stores `local`, or reads it too.
fn touched(function: &Function, local: u64, range: std::ops::Range<usize>, reads: bool) -> bool {
    function.instructions[range].iter().any(|inst| {
        local_operation(inst.op)
            && (reads || inst.op != Op::LocalGet)
            && function.operands[inst.operands.first as usize] == local
    })
}

/// Where the instructions begin that make the value stored at `store`, if
/// they can as well run at `end`.
fn movable_value(
    function: &Function,
    module: &Module,
    store: usize,
    end: usize,
    limit: usize,
    between: &Between,
) -> Option<usize> {
    let refused = if between.effects & kWrites != 0 {
        !0
    } else if between.effects != 0 || between.crosses {
        kWrites | Control
    } else {
        Control
    };
    let mut need = 1u32;
    for start in (limit..store).rev() {
        let inst = &function.instructions[start];
        // The way that leaves in between may read another local set here.
        if inst.op == Op::LocalSet
            || (inst.op == Op::LocalTee && between.crosses)
            || inst.op == Op::Unreachable
            || effects(inst.op) & refused != 0
            || (local_operation(inst.op)
                && touched(
                    function,
                    function.operands[inst.operands.first as usize],
                    store + 1..end,
                    inst.op == Op::LocalTee,
                ))
        {
            return None;
        }
        let (takes, leaves) = stack_effect(function, module, inst)?;
        need = need.checked_sub(leaves)? + takes;
        if need == 0 {
            return Some(start);
        }
    }
    None
}

/// Moves the making of a value to its first read where nothing in between
/// tells the difference. The other reads take it from the local then.
fn sink_values(function: &mut Function, module: &Module, reads: &[u32]) {
    let mut kept = 0usize;
    for i in 0..function.instructions.len() {
        let mut inst = function.instructions[i];
        if inst.op == Op::LocalGet {
            let local = function.operands[inst.operands.first as usize];
            let limit = kept.saturating_sub(kSinkWindow);
            let single = reads[local as usize] == 1;
            if let Some((store, between)) = store_before(function, local, kept, limit)
                && store + 1 != kept
                && (single || !between.crosses)
                && let Some(start) = movable_value(function, module, store, kept, limit, &between)
            {
                function.instructions[start..kept].rotate_left(store + 1 - start);
                kept -= 1;
                if single {
                    continue;
                }
                inst = function.instructions[kept];
                inst.op = Op::LocalTee;
            }
        }
        function.instructions[kept] = inst;
        kept += 1;
    }
    function.instructions.truncate(kept);
}

/// Sorts the relocations as the instructions are now, without those of what
/// is gone.
fn order_relocations(function: &mut Function) -> Result<(), BadAlloc> {
    if function.relocations.is_empty() {
        return Ok(());
    }
    let mut places = Vec::new();
    vector::assign(&mut places, function.operands.len(), 0u32)?;
    for (i, relocation) in function.relocations.iter().enumerate() {
        places[relocation.offset as usize] = i as u32 + 1;
    }
    let mut ordered = Vec::new();
    vector::reserve_move(&mut ordered, function.relocations.len())?;
    for inst in &function.instructions {
        let first = inst.operands.first as usize;
        for &place in &places[first..first + inst.operands.count as usize] {
            if place != 0 {
                vector::push(&mut ordered, function.relocations[place as usize - 1])?;
            }
        }
    }
    function.relocations = ordered;
    Ok(())
}

fn inverse_comparison(op: Op) -> Op {
    const INVERSE: [u16; 10] = [1, 0, 8, 9, 6, 7, 4, 5, 2, 3];
    let code = op.0;
    if !(0x46..=0x5a).contains(&code) || code == 0x50 {
        return Op::Nop;
    }
    let base = if code > 0x50 { 0x51 } else { 0x46 };
    Op(base + INVERSE[(code - base) as usize])
}

fn leaves_truth(op: Op) -> bool {
    let code = op.0;
    (0x45..=0x66).contains(&code)
}

/// The instructions kept so far, whose last ones the next may fold with.
struct Folder<'a> {
    function: &'a mut Function,
    module: &'a Module<'a>,
    /// Which operands a relocation fills in: their values are not known.
    relocated: Vec<bool>,
    kept: usize,
}

impl Folder<'_> {
    /// The operation `back` places before the end.
    fn op(&self, back: usize) -> Op {
        match self.kept.checked_sub(back) {
            Some(at) => self.function.instructions[at].op,
            None => Op::Nop,
        }
    }

    /// The constant `back` places before the end.
    fn constant(&self, back: usize) -> Option<u64> {
        let op = self.op(back);
        if op != Op::I32Const && op != Op::I64Const {
            return None;
        }
        let first = self.function.instructions[self.kept - back].operands.first as usize;
        if self.relocated.get(first) == Some(&true) {
            return None;
        }
        let value = self.function.operands[first];
        Some(if op == Op::I32Const {
            u64::from(value as u32)
        } else {
            value
        })
    }

    fn set_constant(&mut self, back: usize, value: u64) {
        let first = self.function.instructions[self.kept - back].operands.first as usize;
        // An `i32.const` holds its number with the sign.
        self.function.operands[first] = if self.op(back) == Op::I32Const {
            value as i32 as i64 as u64
        } else {
            value
        };
    }

    fn set_op(&mut self, back: usize, op: Op) {
        self.function.instructions[self.kept - back].op = op;
    }

    /// Whether the value that `back` instructions from the end made is zero
    /// or one.
    fn truth(&self, back: usize) -> bool {
        leaves_truth(self.op(back))
            || (self.op(back) == Op::I32And && self.constant(back + 1) == Some(1))
    }

    /// Folds a test of the last value: the condition of a branch or choice.
    fn test(&mut self) {
        loop {
            let twice = self.op(1) == Op::I32Eqz && self.op(2) == Op::I32Eqz;
            if twice || (self.op(1) == Op::I32Ne && self.constant(2) == Some(0)) {
                self.kept -= 2;
            } else if self.op(1) == Op::I64Ne && self.constant(2) == Some(0) {
                self.function.instructions[self.kept - 2].operands.count = 0;
                self.set_op(2, Op::I64Eqz);
                self.set_op(1, Op::I32Eqz);
                return;
            } else {
                return;
            }
        }
    }

    /// The comparison with zero.
    fn is_zero(&mut self, wide: bool) -> bool {
        let last = self.op(1);
        if wide {
            // A truth value in 64 bits.
            let extended = last == Op::I64ExtendI32U;
            if extended {
                self.set_op(1, Op::I32Eqz);
            }
            return extended;
        }
        if inverse_comparison(last) != Op::Nop {
            self.set_op(1, inverse_comparison(last));
            return true;
        }
        if last == Op::I32Eqz && self.truth(2) {
            self.kept -= 1;
            return true;
        }
        false
    }

    /// Folds an operation whose second operand is a constant. True if
    /// nothing of it is left to add.
    fn with_constant(&mut self, inst: &mut Instruction) -> bool {
        let Some(value) = self.constant(1) else {
            return false;
        };
        let wide = self.op(1) == Op::I64Const;
        match inst.op {
            Op::I32Eq | Op::I64Eq if value == 0 => {
                self.kept -= 1;
                inst.op = if wide { Op::I64Eqz } else { Op::I32Eqz };
                self.is_zero(wide)
            }
            Op::I32And if value & 1 != 0 && self.truth(2) => {
                self.kept -= 1;
                true
            }
            Op::I32Mul | Op::I64Mul if value.is_power_of_two() => {
                self.set_constant(1, value.trailing_zeros().into());
                inst.op = if wide { Op::I64Shl } else { Op::I32Shl };
                self.without_shift(value)
            }
            Op::I32DivU | Op::I64DivU if value.is_power_of_two() => {
                self.set_constant(1, value.trailing_zeros().into());
                inst.op = if wide { Op::I64ShrU } else { Op::I32ShrU };
                self.without_shift(value)
            }
            Op::I32RemU | Op::I64RemU if value.is_power_of_two() => {
                self.set_constant(1, value - 1);
                inst.op = if wide { Op::I64And } else { Op::I32And };
                false
            }
            Op::I32And | Op::I64And => self.masks(value, inst.op),
            _ => false,
        }
    }

    /// Whether what is before the constant at the end has none but the bits
    /// of `mask` already. Joins a mask before with this one.
    fn masks(&mut self, mask: u64, and: Op) -> bool {
        let bits = match self.op(2) {
            Op::I32Load8U | Op::I64Load8U => 0xff,
            Op::I32Load16U | Op::I64Load16U => 0xffff,
            Op::I64Load32U | Op::I64ExtendI32U => 0xffff_ffff,
            before if before == and => match self.constant(3) {
                Some(bits) => bits,
                None => return false,
            },
            _ => return false,
        };
        let joined = self.op(2) == and;
        if bits & mask != bits && !joined {
            return false;
        }
        self.kept -= 1;
        if joined {
            self.set_constant(2, bits & mask);
        }
        true
    }

    /// Drops the mask of a value of which only the lowest `bits` are stored.
    fn unmask_stored(&mut self, bits: u32) {
        let mask = (1u64 << bits) - 1;
        if (self.op(1) == Op::I32And || self.op(1) == Op::I64And)
            && self.constant(2).is_some_and(|value| value & mask == mask)
        {
            self.kept -= 2;
        }
    }

    /// Drops the shift by nothing that a factor of one is.
    fn without_shift(&mut self, factor: u64) -> bool {
        self.kept -= usize::from(factor == 1);
        factor == 1
    }

    /// Drops the mask of a shift's count, which the shift applies itself.
    fn unmask_count(&mut self, wide: bool) {
        let mask = if wide { 63 } else { 31 };
        let extended = usize::from(wide && self.op(1) == Op::I64ExtendI32U);
        let and = self.op(1 + extended);
        if (and == Op::I32And || and == Op::I64And)
            && self
                .constant(2 + extended)
                .is_some_and(|value| value & mask == mask)
        {
            let last = self.function.instructions[self.kept - 1];
            self.kept -= 2 + extended;
            if extended != 0 {
                self.keep(last);
            }
        }
    }

    /// Where the instructions of the last value begin.
    fn value_start(&self, end: usize) -> Option<usize> {
        let mut need = 1u32;
        for at in (end.saturating_sub(kSinkWindow)..end).rev() {
            let inst = &self.function.instructions[at];
            let (takes, leaves) = stack_effect(self.function, self.module, inst)?;
            need = need.checked_sub(leaves)? + takes;
            if need == 0 {
                return Some(at);
            }
        }
        None
    }

    /// Adds the negative of a value: subtracts it.
    fn subtracts(&mut self, op: Op) -> bool {
        let (difference, zero) = if op == Op::I64Add {
            (Op::I64Sub, Op::I64Const)
        } else {
            (Op::I32Sub, Op::I32Const)
        };
        if self.op(1) != difference {
            return false;
        }
        let Some(start) = self.value_start(self.kept - 1) else {
            return false;
        };
        let Some(at) = start.checked_sub(1) else {
            return false;
        };
        if self.function.instructions[at].op != zero || self.constant(self.kept - at) != Some(0) {
            return false;
        }
        self.function.instructions.copy_within(start..self.kept, at);
        self.kept -= 1;
        true
    }

    fn keep(&mut self, inst: Instruction) {
        self.function.instructions[self.kept] = inst;
        self.kept += 1;
    }

    fn add(&mut self, mut inst: Instruction) {
        let last = self.op(1);
        let gone = match inst.op {
            Op::I32WrapI64 if last == Op::I64ExtendI32U || last == Op::I64ExtendI32S => {
                self.kept -= 1;
                true
            }
            Op::I32Eqz => self.is_zero(false),
            Op::I64Eqz => self.is_zero(true),
            Op::If | Op::BrIf | Op::Select => {
                self.test();
                false
            }
            Op::I32Add | Op::I64Add => self.subtracts(inst.op),
            Op::I32Shl | Op::I32ShrS | Op::I32ShrU => {
                self.unmask_count(false);
                false
            }
            Op::I64Shl | Op::I64ShrS | Op::I64ShrU => {
                self.unmask_count(true);
                false
            }
            Op::I32Store8 | Op::I64Store8 => {
                self.unmask_stored(8);
                false
            }
            Op::I32Store16 | Op::I64Store16 => {
                self.unmask_stored(16);
                false
            }
            _ => self.with_constant(&mut inst),
        };
        if !gone {
            self.keep(inst);
        }
    }
}

/// Says with one instruction what two or three in a row say.
fn fold_operations(function: &mut Function, module: &Module) -> Result<(), BadAlloc> {
    let mut relocated = Vec::new();
    if !function.relocations.is_empty() {
        vector::assign(&mut relocated, function.operands.len(), false)?;
        for relocation in &function.relocations {
            relocated[relocation.offset as usize] = true;
        }
    }
    let mut folder = Folder {
        function,
        module,
        relocated,
        kept: 0,
    };
    for i in 0..folder.function.instructions.len() {
        let inst = folder.function.instructions[i];
        folder.add(inst);
    }
    let kept = folder.kept;
    function.instructions.truncate(kept);
    Ok(())
}

/// Drops the stores to locals that nothing reads, and what made the values
/// for them and for a `drop`.
fn drop_unread(function: &mut Function, uses: &mut Vec<u32>) -> Result<(), BadAlloc> {
    count_reads(function, uses)?;
    let mut again = true;
    while again {
        again = false;
        let mut kept = 0;
        for i in 0..function.instructions.len() {
            let mut inst = function.instructions[i];
            if inst.op == Op::Drop
                || (inst.op == Op::LocalSet || inst.op == Op::LocalTee)
                    && uses[function.operands[inst.operands.first as usize] as usize] == 0
            {
                if inst.op == Op::LocalTee {
                    continue;
                }
                let mut stored = false;
                let begin = unread_value(function, kept, uses, &mut stored);
                if begin != kept {
                    kept = begin;
                    if stored {
                        function.instructions[kept - 1].op = Op::LocalSet;
                    }
                    again = true;
                    continue;
                }
                if kept != 0 && function.instructions[kept - 1].op == Op::LocalTee {
                    function.instructions[kept - 1].op = Op::LocalSet;
                    continue;
                }
                inst.op = Op::Drop;
                inst.operands.count = 0;
            }
            function.instructions[kept] = inst;
            kept += 1;
        }
        function.instructions.truncate(kept);
    }
    Ok(())
}

/// Drops the locals that no instruction names.
fn drop_unnamed(function: &mut Function, uses: &mut Vec<u32>) -> Result<(), BadAlloc> {
    vector::assign(uses, function.locals.len(), 0)?;
    for inst in &function.instructions {
        if local_operation(inst.op) {
            uses[function.operands[inst.operands.first as usize] as usize] = 1;
        }
    }
    let mut next = function.parameter_count;
    for (i, use_entry) in uses[..function.locals.len()].iter_mut().enumerate() {
        if i < function.parameter_count as usize {
            *use_entry = i as u32;
        } else if *use_entry != 0 {
            *use_entry = next;
            function.locals[next as usize] = function.locals[i];
            next = next.wrapping_add(1);
        }
    }
    function.locals.truncate(next as usize);
    for inst in &function.instructions {
        if local_operation(inst.op) {
            let operand = &mut function.operands[inst.operands.first as usize];
            *operand = uses[*operand as usize].into();
        }
    }
    Ok(())
}

/// Brings values to where they are read, and says the rest with fewer
/// instructions.
fn shorten(function: &mut Function, module: &Module, uses: &mut Vec<u32>) -> Result<(), BadAlloc> {
    tidy_control(function)?;
    // While each value still has its own store.
    drop_unread(function, uses)?;
    sink_values(function, module, uses);
    keep_on_stack(function, module, uses)?;
    fold_operations(function, module)
}

pub fn cleanup_locals(
    function: &mut Function,
    module: &Module,
    optimize: bool,
) -> Result<(), BadAlloc> {
    let mut uses = Vec::new();
    if !optimize {
        return drop_unnamed(function, &mut uses);
    }
    shorten(function, module, &mut uses)?;
    drop_unnamed(function, &mut uses)?;
    reuse_locals(function, module)?;
    // Copies that are gone lay between values and their reads, and were all
    // that some blocks had in them.
    tidy_control(function)?;
    drop_held_constants(function)?;
    shorten(function, module, &mut uses)?;
    drop_unnamed(function, &mut uses)?;
    order_relocations(function)
}
