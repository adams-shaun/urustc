//! Paths that a constant decides, up to the return of the function.
//!
//! Where several ways join, one of them can bring a constant that answers all
//! the tests from there on. A hash function that has nothing left over from the
//! last call has nothing to fill up first, and with a known length nothing
//! remains to be tested. Such a way gets a block of its own that holds what is
//! left to do. The other ways lose nothing, and as the block returns, no value
//! has to be joined after it.
use super::function_ir_h::*;
use super::lowir_instruction_h::*;
use super::lowir_local_model_h::BlockKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::{
    fold_binary, fold_compare, fold_convert, fold_copy, fold_unary, literal_constant,
};
use crate::compat::{BadAlloc, vector};

/// The most instructions that a walk looks at.
const kLooked: usize = 160;
/// The most instructions that a copy has.
const kCopied: usize = 64;
/// A copy answers this many tests at least.
const kTests: usize = 2;
/// Each of them pays for this many instructions.
const kCopiedPerTest: usize = 16;
/// The most copies in one function.
const kCopies: usize = 8;

pub static COPY_DECIDED_PATHS: PassFunction = PassFunction {
    run: copy_decided_paths,
};

/// A walk from an edge to the return.
#[derive(Default)]
struct Walk {
    /// What the values computed on the way are here.
    values: Vec<(TempId, Value)>,
    blocks: Vec<BlockId>,
    looked: usize,
    copied: usize,
    tests: usize,
}

impl Walk {
    fn here(&self, v: Value) -> Value {
        self.before(v, self.values.len())
    }

    /// What a value was when `count` values were known.
    fn before(&self, v: Value, count: usize) -> Value {
        if !v.is(ValueKind::Temp) {
            return v;
        }
        let known = self.values[..count].iter().rev();
        let mut known = known.filter(|known| known.0 == v.index);
        known.next().map_or(v, |known| known.1)
    }

    /// Follows the edge `from` -> `at`. With `copy`, puts what has to be done
    /// into that block. Says whether every test has an answer up to the return.
    fn follow(
        &mut self,
        body: &mut FunctionBody,
        flags: &[u8],
        (mut from, mut at): (BlockId, BlockId),
        copy: Option<BlockId>,
    ) -> Result<bool, BadAlloc> {
        self.values.clear();
        self.blocks.clear();
        (self.looked, self.copied, self.tests) = (0, 0, 0);
        let mut last = kNoId;
        loop {
            let plain = flags
                .get(at as usize)
                .is_some_and(|flags| flags & (BF_HANDLER | BF_ADDRESS) == 0);
            if !plain || self.blocks.contains(&at) {
                return Ok(false);
            }
            vector::push(&mut self.blocks, at)?;
            let mut next = kNoId;
            let mut i = body.blocks[at as usize].first;
            // The phis of a loop may change places: all take what was known
            // on the edge.
            let entered = self.values.len();
            while let Some(&inst) = body.instructions.get(i as usize) {
                self.looked += 1;
                if self.looked > kLooked {
                    return Ok(false);
                }
                if inst.op == Opcode::Phi {
                    let value = self.before(phi_incoming(body, &inst, from), entered);
                    vector::push(&mut self.values, (inst.result, value))?;
                    i = inst.next;
                    continue;
                }
                match inst.op {
                    Opcode::Jump => next = inst.ops[0].index,
                    Opcode::Branch => {
                        let test = self.here(inst.ops[0]);
                        if !test.is(ValueKind::Integer) {
                            return Ok(false);
                        }
                        let bits = body.literals[test.index as usize];
                        let to = if bits.low | bits.high != 0 { 1 } else { 2 };
                        next = inst.ops[to].index;
                        self.tests += 1;
                    }
                    _ => {
                        if let Some(value) = self.answer(body, &inst)? {
                            vector::push(&mut self.values, (inst.result, value))?;
                            i = inst.next;
                            continue;
                        }
                        let ends = inst.op == Opcode::Return;
                        if !ends && !can_copy(&inst) {
                            return Ok(false);
                        }
                        self.copied += 1;
                        if self.copied > kCopied {
                            return Ok(false);
                        }
                        if let Some(copy) = copy {
                            last = self.append(body, (copy, last), i)?;
                        }
                        if ends {
                            return Ok(true);
                        }
                    }
                }
                i = inst.next;
            }
            if next == kNoId {
                return Ok(false);
            }
            (from, at) = (at, next);
        }
    }

    /// The constant that an instruction computes here.
    fn answer(
        &self,
        body: &mut FunctionBody,
        inst: &Instruction,
    ) -> Result<Option<Value>, BadAlloc> {
        let (x, y) = (self.here(inst.ops[0]), self.here(inst.ops[1]));
        if !inst.r#type.is_integer() || !x.is(ValueKind::Integer) {
            return Ok(None);
        }
        let none = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let (mut a, mut b, mut out) = (none, none, none);
        literal_constant(body, x, &mut a);
        let both = y.is(ValueKind::Integer) && literal_constant(body, y, &mut b);
        let folded = match inst.op {
            Opcode::Binary if both => {
                fold_binary(BinaryOp(inst.sub), inst.r#type, &a, &b, &mut out)?
            }
            Opcode::Compare if both => {
                fold_compare(ComparePredicate(inst.sub), inst.r#type, &a, &b, &mut out)?
            }
            Opcode::Unary => fold_unary(UnaryOp(inst.sub), inst.r#type, &a, &mut out),
            Opcode::Convert => {
                let source = convert_source_type(inst);
                fold_convert(ConvertOp(inst.sub), inst.r#type, source, &a, &mut out)?
            }
            Opcode::Copy => fold_copy(inst.r#type, &a, &mut out),
            Opcode::Select => {
                let taken = if a.bits.low | a.bits.high != 0 { 1 } else { 2 };
                return Ok(Some(self.here(inst.ops[taken])));
            }
            _ => false,
        };
        Ok(match folded {
            true => Some(literal_value(body, out.kind, out.float_kind, out.bits)?),
            false => None,
        })
    }

    /// Copies the instruction `id` to the end of a block.
    fn append(
        &mut self,
        body: &mut FunctionBody,
        (copy, last): (BlockId, InstId),
        id: InstId,
    ) -> Result<InstId, BadAlloc> {
        let mut inst = body.instructions[id as usize];
        for v in &mut inst.ops {
            *v = self.here(*v);
        }
        if inst.extra_count != 0 {
            let mut row = Vec::new();
            for k in 0..inst.extra_count {
                let v = self.here(body.operands[(inst.extra_first + k) as usize]);
                vector::push(&mut row, v)?;
            }
            inst.extra_first = append_operands(body, &row, inst.extra_count)?;
        }
        inst.next = kNoId;
        let old = inst.result;
        let new = append_copy(body, ArgumentFactsSource::SameBody, id, &inst)?;
        if old != kNoId {
            let ty = body.temps[old as usize].r#type;
            let result = append_temp(body, ty, new)?;
            body.instructions[new as usize].result = result;
            vector::push(&mut self.values, (old, Value::temp(result)))?;
        }
        insert_after(body, copy, last, new);
        Ok(new)
    }
}

/// Whether an instruction may be done in a copy of its block instead.
fn can_copy(inst: &Instruction) -> bool {
    is_pure(inst)
        || matches!(
            inst.op,
            Opcode::Load | Opcode::Store | Opcode::CopyObject | Opcode::ZeroInit
        )
}

/// Whether a phi of the block gets an integer constant from `from`.
fn brings_constant(body: &FunctionBody, block: BlockId, from: BlockId) -> bool {
    let mut i = body.blocks[block as usize].first;
    while let Some(phi) = body.instructions.get(i as usize) {
        if phi.op != Opcode::Phi {
            break;
        }
        if phi_incoming(body, phi, from).is(ValueKind::Integer) {
            return true;
        }
        i = phi.next;
    }
    false
}

pub fn copy_decided_paths(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let starts = |body: &FunctionBody, b: BlockId| {
        let first = body.blocks[b as usize].first;
        let first = body.instructions.get(first as usize);
        first.is_some_and(|inst| inst.op == Opcode::Phi)
    };
    let mut joins = Vec::new();
    for &b in &context.body.layout {
        if starts(&context.body, b) {
            vector::push(&mut joins, b)?;
        }
    }
    if joins.is_empty() {
        return Ok(false);
    }
    context.ensure_cfg()?;
    let mut walk = Walk::default();
    let mut copies = Vec::new();
    for join in joins {
        for k in 0..context.cfg.pred.row_slice(join).len() {
            let cfg = &context.cfg;
            let from = cfg.pred.row_slice(join)[k];
            let twice = cfg.pred.row_slice(join).iter().filter(|&&p| p == from);
            if copies.len() == kCopies
                || twice.count() != 1
                || !cfg.reachable(from)
                || cfg.dominates(join, from)
                || !brings_constant(&context.body, join, from)
            {
                continue;
            }
            let body = &mut *context.body;
            let literals = body.literals.len();
            let decided = walk.follow(body, &cfg.flags, (from, join), None)?;
            body.literals.truncate(literals);
            if !decided || walk.tests < kTests || walk.copied > kCopiedPerTest * walk.tests {
                continue;
            }
            let copy = append_block(body, BlockKind::Thread)?;
            walk.follow(body, &cfg.flags, (from, join), Some(copy))?;
            let last = body.blocks[from as usize].last;
            redirect_successors(body, last, join, copy);
            remove_phi_incoming(body, join, from);
            vector::push(&mut copies, (from, copy))?;
        }
    }
    if copies.is_empty() {
        return Ok(false);
    }
    let mut layout = Vec::new();
    for &b in &context.body.layout {
        vector::push(&mut layout, b)?;
        for &(from, copy) in &copies {
            if from == b {
                vector::push(&mut layout, copy)?;
            }
        }
    }
    context.body.layout = layout;
    context.invalidate_cfg();
    Ok(true)
}
