use super::lowir_instruction_h::kNoId;
use super::lowir_types_h::TypeKind;
use super::mir_h::*;

pub fn flags_dead_after(insts: &[Inst], i: u32, end: u32) -> bool {
    flags_dead((i.wrapping_add(1)..end).map(|k| &insts[k as usize]), false)
}

pub fn flags_dead_after_o2(insts: &[Inst], i: u32, end: u32, allow_fmov: bool) -> bool {
    flags_dead(
        (i.wrapping_add(1)..end).map(|k| &insts[k as usize]),
        allow_fmov,
    )
}

#[inline(always)]
pub(super) fn flags_dead_in(suffix: &[Inst]) -> bool {
    flags_dead(suffix.iter(), false)
}

#[inline(always)]
fn flags_dead<'a>(insts: impl Iterator<Item = &'a Inst>, allow_fmov: bool) -> bool {
    for inst in insts {
        match inst.opcode() {
            Op::Mov
            | Op::Load
            | Op::Store
            | Op::Lea
            | Op::Movzx
            | Op::Sext
            | Op::Zext
            | Op::Nop => {}
            Op::FMov if allow_fmov => {}
            Op::Cmp
            | Op::Test
            | Op::Bt
            | Op::Add
            | Op::Sub
            | Op::And
            | Op::Or
            | Op::Xor
            | Op::Neg
            | Op::Imul
            | Op::Bsf
            | Op::Bsr
            | Op::Popcnt
            | Op::Blsr
            | Op::Blsi
            | Op::Andn
            | Op::Idiv
            | Op::Div
            | Op::MulWide
            | Op::ImulWide
            | Op::FCmp
            | Op::LockXadd
            | Op::LockAdd
            | Op::LockCmpxchg
            | Op::Call
            | Op::Ret
            | Op::Jmp
            | Op::JumpTable => return true,
            Op::Shl | Op::Shr | Op::Sar => {
                if inst.ops[1].kind == OperandKind::Imm
                    && (inst.ops[1].imm & if inst.r#type == TypeKind::U32 { 31 } else { 63 }) != 0
                {
                    return true;
                }
                if inst.ops[1].kind == OperandKind::Imm {
                    return false;
                }
            }
            Op::Rol | Op::Ror | Op::Shlx | Op::Shrx | Op::Sarx => {}
            _ => return false,
        }
    }
    false
}
pub fn plain_gpr(op: &Operand) -> bool {
    op.kind == OperandKind::Reg && op.reg < 16
}
pub fn narrow_kind(t: TypeKind) -> bool {
    t == TypeKind::I32 || t == TypeKind::U32
}
pub fn wide_kind(t: TypeKind) -> bool {
    t == TypeKind::Void || t == TypeKind::Ptr || t == TypeKind::I64
}
/// The registers that emitting `inst` may overwrite beside its operands: the
/// emitter's scratch registers, for all but a simple instruction.
pub fn scratch_taken(inst: &Inst, i386: bool) -> &'static [Reg] {
    match (simple_inst(inst), i386) {
        (true, _) => &[],
        (false, false) => &[R10, R11],
        (false, true) => &[RBX, RDI],
    }
}
#[inline(always)]
pub fn simple_inst(inst: &Inst) -> bool {
    match inst.opcode() {
        Op::Mov
        | Op::Load
        | Op::Lea
        | Op::Add
        | Op::Sub
        | Op::And
        | Op::Or
        | Op::Xor
        | Op::Imul
        | Op::Neg
        | Op::Not
        | Op::Shl
        | Op::Shr
        | Op::Sar
        | Op::Rol
        | Op::Ror
        | Op::Blsr
        | Op::Blsi
        | Op::Andn
        | Op::Shlx
        | Op::Shrx
        | Op::Sarx
        | Op::Setcc
        | Op::Cmov
        | Op::Movzx
        | Op::Sext
        | Op::Zext
        | Op::Cmp
        | Op::Test
        | Op::Bt
        | Op::Store
        | Op::Nop => {}
        _ => return false,
    }
    for op in &inst.ops[..inst.nops as usize] {
        if (op.kind == OperandKind::Mem && op.symbol != kNoId)
            || op.kind == OperandKind::Symbol
            || (op.kind == OperandKind::Imm && op.imm as i32 as i64 != op.imm)
            || (op.kind == OperandKind::Reg && op.reg >= 16)
            || (op.kind == OperandKind::Mem && op.index != kNoReg && op.index >= 16)
        {
            return false;
        }
    }
    true
}
pub fn written_reg(inst: &Inst) -> Reg {
    let op = inst.opcode();
    if op == Op::Store
        || op == Op::Cmp
        || op == Op::Test
        || op == Op::Bt
        || op == Op::Nop
        || inst.ops[0].kind != OperandKind::Reg
    {
        return kNoReg;
    }
    inst.ops[0].reg
}
