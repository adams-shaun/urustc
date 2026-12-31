use super::allocation_cpp::Error;
use super::call_abi_h::value_bytes;
use super::function_selector_h::Selecting;
use super::internal_error_h::InternalError;
use super::lowir_instruction_h::{Instruction, Value, convert_source_type, kNoId};
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, Type, TypeKind, ValueKind, integer_bits};
use super::mir_h::*;
use super::selector_facts_h::{TF_ROTATED, kFoldAndn1, kFoldBlsi, kFoldBlsr, kFoldShiftMod32};
use super::type_kinds_h::{
    narrow_integer, signed_integer, signed_narrow, signed_of, unsigned_narrow, unsigned_of,
};

fn flip_sign(kind: TypeKind) -> TypeKind {
    match kind {
        TypeKind::I8 => TypeKind::U8,
        TypeKind::I16 => TypeKind::U16,
        TypeKind::I32 => TypeKind::U32,
        TypeKind::U8 => TypeKind::I8,
        TypeKind::U16 => TypeKind::I16,
        TypeKind::U32 => TypeKind::I32,
        _ => kind,
    }
}
fn bits_of(kind: TypeKind) -> u32 {
    if kind == TypeKind::Ptr {
        64
    } else {
        integer_bits(kind)
    }
}
impl<'q> Selecting<'q> {
    pub(crate) fn emit_rotate(
        &mut self,
        inst: &Instruction,
        kind: TypeKind,
        left: u32,
    ) -> Result<(), Error> {
        if (u32::from(kFoldBlsr)..=u32::from(kFoldAndn1)).contains(&left) {
            return self.emit_bmi1(inst, kind, left as u8);
        }
        let body = self.body();
        if left >= 254 {
            let rol = left == 255;
            let first = &body.instructions
                [body.temps[self.resolve(inst.ops[0]).index as usize].def as usize];
            let second = &body.instructions
                [body.temps[self.resolve(inst.ops[1]).index as usize].def as usize];
            let shift = if (BinaryOp(first.sub) == BinaryOp::Shl) == rol {
                first
            } else {
                second
            };
            let x = self.resolve(shift.ops[0]);
            let mut cv = self.resolve(shift.ops[1]);
            while cv.kind == ValueKind::Temp
                && self.state_.temps_[cv.index as usize].flags & TF_ROTATED != 0
            {
                let cdef = &body.instructions[body.temps[cv.index as usize].def as usize];
                cv = if cdef.op == Opcode::Convert {
                    self.resolve(cdef.ops[0])
                } else {
                    let a0 = self.resolve(cdef.ops[0]);
                    if a0.kind == ValueKind::Integer {
                        self.resolve(cdef.ops[1])
                    } else {
                        a0
                    }
                };
            }
            let a = crate::compat::cpp_try!(self.rm_operand(
                x,
                inst.r#type,
                self.state_.select_scratch_,
            ));
            let ct = self.type_of(cv);
            let load_ty = if ct.kind() == TypeKind::I128 {
                TypeKind::I64
            } else {
                ct.kind()
            };
            let c = crate::compat::cpp_try!(self.rm_operand(cv, ct, self.state_.emit_scratch_,));
            crate::compat::cpp_try!(self.load_into(RCX, c, load_ty));
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(x),
                kNoReg,
                1u32 << RCX,
            ));
            if a.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(Op::Load, kind, Operand::make_reg(d), a));
            } else if kind == TypeKind::U32 && a.kind == OperandKind::Reg && a.reg != d {
                crate::compat::cpp_try!(self.emit2(
                    Op::Zext,
                    TypeKind::U32,
                    Operand::make_reg(d),
                    a,
                ));
            } else {
                crate::compat::cpp_try!(self.load_into(d, a, TypeKind::I64));
            }
            crate::compat::cpp_try!(self.emit2(
                if rol { Op::Rol } else { Op::Ror },
                kind,
                Operand::make_reg(d),
                Operand::make_reg(RCX),
            ));
            return self.finish_result(inst, d);
        }
        let width = crate::compat::cpp_try!(value_bytes(inst.r#type)) * 8;
        let x = self.resolve(
            body.instructions[body.temps[self.resolve(inst.ops[0]).index as usize].def as usize]
                .ops[0],
        );
        let a =
            crate::compat::cpp_try!(self.rm_operand(x, inst.r#type, self.state_.select_scratch_,));
        let d = crate::compat::cpp_try!(self.result_reg(inst, self.dying_reg(x), kNoReg, 0));
        if a.kind == OperandKind::Mem {
            crate::compat::cpp_try!(self.emit2(Op::Load, kind, Operand::make_reg(d), a));
        } else {
            crate::compat::cpp_try!(self.load_into(d, a, TypeKind::I64));
        }
        let rol = left * 2 <= width;
        crate::compat::cpp_try!(self.emit2(
            if rol { Op::Rol } else { Op::Ror },
            if kind == TypeKind::U32 {
                TypeKind::U32
            } else {
                TypeKind::I64
            },
            Operand::make_reg(d),
            Operand::make_imm(if rol { left } else { width - left } as i64, 0),
        ));
        self.finish_result(inst, d)
    }

    fn emit_bmi1(&mut self, inst: &Instruction, kind: TypeKind, tag: u8) -> Result<(), Error> {
        let body = self.body();
        let wide_mem = matches!(kind, TypeKind::U32 | TypeKind::I32 | TypeKind::I64);
        let op_ty = if kind == TypeKind::I64 {
            TypeKind::I64
        } else {
            TypeKind::U32
        };
        if tag == kFoldBlsr || tag == kFoldBlsi {
            let a0 = self.resolve(inst.ops[0]);
            let x = if a0.kind == ValueKind::Temp
                && self.state_.temps_[a0.index as usize].flags & TF_ROTATED != 0
            {
                self.resolve(inst.ops[1])
            } else {
                a0
            };
            let mut src = if wide_mem {
                self.rm_operand(x, inst.r#type, self.state_.select_scratch_)?
            } else {
                self.reg_operand(x, inst.r#type, self.state_.select_scratch_)?
            };
            if !matches!(src.kind, OperandKind::Reg | OperandKind::Mem) {
                self.load_into(self.state_.select_scratch_, src, kind)?;
                src = Operand::make_reg(self.state_.select_scratch_);
            }
            let d = self.result_reg(inst, self.dying_reg(x), kNoReg, 0)?;
            self.emit2(
                if tag == kFoldBlsr { Op::Blsr } else { Op::Blsi },
                op_ty,
                Operand::make_reg(d),
                src,
            )?;
            if kind == TypeKind::I32 {
                self.normalize_result(inst, d, kind)?;
            }
            return self.finish_result(inst, d);
        }

        let k = usize::from(tag == kFoldAndn1);
        let inv_temp = self.resolve(inst.ops[k]);
        let inv_def = &body.instructions[body.temps[inv_temp.index as usize].def as usize];
        let inv_x = if inv_def.op == Opcode::Unary {
            self.resolve(inv_def.ops[0])
        } else {
            let d0 = self.resolve(inv_def.ops[0]);
            if d0.kind == ValueKind::Integer {
                self.resolve(inv_def.ops[1])
            } else {
                d0
            }
        };
        let other = self.resolve(inst.ops[1 - k]);
        let s1 = self.reg_operand(inv_x, inst.r#type, self.state_.select_scratch_)?;
        let mut s2 = if wide_mem {
            self.rm_operand(other, inst.r#type, self.state_.emit_scratch_)?
        } else {
            self.reg_operand(other, inst.r#type, self.state_.emit_scratch_)?
        };
        if !matches!(s2.kind, OperandKind::Reg | OperandKind::Mem) {
            self.load_into(self.state_.emit_scratch_, s2, kind)?;
            s2 = Operand::make_reg(self.state_.emit_scratch_);
        }
        let andn_ty = if kind == TypeKind::I64 || (kind == TypeKind::I32 && s2.is_reg()) {
            TypeKind::I64
        } else {
            TypeKind::U32
        };
        let d = self.result_reg(inst, self.dying_reg(inv_x), self.dying_reg(other), 0)?;
        self.emit3(Op::Andn, andn_ty, Operand::make_reg(d), s1, s2)?;
        if kind == TypeKind::I32 && andn_ty != TypeKind::I64 {
            self.normalize_result(inst, d, kind)?;
        }
        self.finish_result(inst, d)
    }

    pub(crate) fn emit_bmi2_shift(&mut self, inst: &Instruction) -> Result<(), Error> {
        let body = self.body();
        let kind = inst.r#type.kind();
        let op = BinaryOp(inst.sub);
        let mop = match op {
            BinaryOp::Shl => Op::Shlx,
            BinaryOp::UShr => Op::Shrx,
            _ => Op::Sarx,
        };
        let mut cv = self.resolve(inst.ops[1]);
        let unmasked32 =
            self.state_.level_ >= 1 && self.state_.rotate_[inst.result as usize] == kFoldShiftMod32;
        if unmasked32 {
            while cv.kind == ValueKind::Temp
                && self.state_.temps_[cv.index as usize].flags & TF_ROTATED != 0
            {
                let cdef = &body.instructions[body.temps[cv.index as usize].def as usize];
                cv = if cdef.op == Opcode::Convert {
                    self.resolve(cdef.ops[0])
                } else {
                    let a0 = self.resolve(cdef.ops[0]);
                    if a0.kind == ValueKind::Integer {
                        self.resolve(cdef.ops[1])
                    } else {
                        a0
                    }
                };
            }
        }
        let bounded32 = unmasked32
            || (self.state_.level_ >= 1
                && matches!(kind, TypeKind::U32 | TypeKind::I32)
                && cv.kind == ValueKind::Temp
                && cv.index >= body.parameter_count
                && {
                    let cdef = body.temps[cv.index as usize].def;
                    cdef != kNoId && {
                        let ci = &body.instructions[cdef as usize];
                        ci.op == Opcode::Binary && {
                            let (a0, a1) = (self.resolve(ci.ops[0]), self.resolve(ci.ops[1]));
                            let rhs = if a1.kind == ValueKind::Integer {
                                Some(self.literal(a1))
                            } else if BinaryOp(ci.sub) == BinaryOp::And
                                && a0.kind == ValueKind::Integer
                            {
                                Some(self.literal(a0))
                            } else {
                                None
                            };
                            rhs.is_some_and(|lit| {
                                lit.high == 0
                                    && ((BinaryOp(ci.sub) == BinaryOp::And && lit.low <= 31)
                                        || (BinaryOp(ci.sub) == BinaryOp::UMod
                                            && lit.low > 0
                                            && lit.low <= 32))
                            })
                        }
                    }
                });

        let c = self.reg_operand(cv, self.type_of(cv), self.state_.emit_scratch_)?;
        let mut a = self.rm_operand(inst.ops[0], inst.r#type, self.state_.select_scratch_)?;
        let direct32 = bounded32 && matches!(kind, TypeKind::U32 | TypeKind::I32);
        let direct64 = matches!(kind, TypeKind::I64 | TypeKind::Ptr);

        if direct32 || direct64 {
            if !matches!(a.kind, OperandKind::Reg | OperandKind::Mem) {
                self.load_into(
                    self.state_.select_scratch_,
                    a,
                    if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                )?;
                a = Operand::make_reg(self.state_.select_scratch_);
            }
            let d = self.result_reg(inst, self.dying_reg(inst.ops[0]), self.dying_reg(cv), 0)?;
            let shift_ty = if direct32 {
                TypeKind::U32
            } else {
                TypeKind::I64
            };
            self.emit3(mop, shift_ty, Operand::make_reg(d), a, c)?;
            if direct32 && kind == TypeKind::I32 {
                self.normalize_result(inst, d, kind)?;
            }
            return self.finish_result(inst, d);
        }

        let need_pre_norm = (op == BinaryOp::UShr && signed_integer(kind) && kind != TypeKind::I64)
            || (op == BinaryOp::Shr && narrow_integer(kind) && !signed_integer(kind));
        if a.kind == OperandKind::Mem {
            self.emit2(
                Op::Load,
                if op == BinaryOp::UShr {
                    unsigned_of(kind)
                } else if op == BinaryOp::Shr {
                    signed_of(kind)
                } else {
                    kind
                },
                Operand::make_reg(self.state_.select_scratch_),
                a,
            )?;
            a = Operand::make_reg(self.state_.select_scratch_);
        } else if a.kind != OperandKind::Reg {
            self.load_into(self.state_.select_scratch_, a, TypeKind::I64)?;
            if need_pre_norm {
                self.normalize(
                    self.state_.select_scratch_,
                    if op == BinaryOp::UShr {
                        unsigned_of(kind)
                    } else {
                        signed_of(kind)
                    },
                )?;
            }
            a = Operand::make_reg(self.state_.select_scratch_);
        } else if need_pre_norm {
            self.load_into(self.state_.select_scratch_, a, TypeKind::I64)?;
            self.normalize(
                self.state_.select_scratch_,
                if op == BinaryOp::UShr {
                    unsigned_of(kind)
                } else {
                    signed_of(kind)
                },
            )?;
            a = Operand::make_reg(self.state_.select_scratch_);
        }
        let d = self.result_reg(inst, self.dying_reg(inst.ops[0]), self.dying_reg(cv), 0)?;
        self.emit3(mop, TypeKind::I64, Operand::make_reg(d), a, c)?;
        if op == BinaryOp::Shl {
            if !super::emit_values_cpp::fits_unnormalized_bits(
                self.state_.fits_[inst.result as usize] as u32,
                kind,
            ) {
                self.normalize_result(inst, d, kind)?;
            }
        } else if need_pre_norm {
            self.normalize_result(inst, d, kind)?;
        }
        self.finish_result(inst, d)
    }

    pub fn emit_int_convert(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = ConvertOp(inst.sub);
        let st = convert_source_type(inst).kind();
        let dt = inst.r#type.kind();
        {
            let src = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                convert_source_type(inst),
                self.state_.select_scratch_,
            ));
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[0]),
                kNoReg,
                0,
            ));
            if src.kind == OperandKind::Mem && op == ConvertOp::Trunc {
                crate::compat::cpp_try!(self.emit2(Op::Load, dt, Operand::make_reg(d), src,));
                if dt == TypeKind::I1 {
                    crate::compat::cpp_try!(self.normalize(d, dt));
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            if src.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(Op::Load, st, Operand::make_reg(d), src,));
            } else {
                crate::compat::cpp_try!(self.load_into(d, src, TypeKind::I64));
            }
            let v = self.resolve(inst.ops[0]);
            let raw = src.kind == OperandKind::Reg
                && v.kind == ValueKind::Temp
                && (self.low_read(v.index)
                    || (inst.ops[0].kind == ValueKind::Temp && self.low_read(inst.ops[0].index)));
            match op {
                ConvertOp::SExt => {
                    if raw && signed_narrow(st) {
                        crate::compat::cpp_try!(self.normalize(d, st));
                    }
                    if st == TypeKind::I1 {
                        crate::compat::cpp_try!(self.emit1(
                            Op::Neg,
                            TypeKind::Void,
                            Operand::make_reg(d),
                        ));
                    } else if unsigned_narrow(st) {
                        crate::compat::cpp_try!(self.normalize(d, flip_sign(st)));
                    }
                    if unsigned_narrow(dt) || dt == TypeKind::I1 {
                        crate::compat::cpp_try!(self.normalize(d, dt));
                    }
                }
                ConvertOp::ZExt => {
                    if signed_narrow(st) {
                        crate::compat::cpp_try!(self.normalize(d, flip_sign(st)));
                    } else if raw && unsigned_narrow(st) {
                        crate::compat::cpp_try!(self.normalize(d, st));
                    }
                    if bits_of(dt) <= bits_of(st) {
                        crate::compat::cpp_try!(self.normalize(d, dt));
                    }
                }
                _ => crate::compat::cpp_try!(self.normalize(d, dt)),
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_high_product(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let body = self.body();
            let def_of = |s: &Self, v: Value| -> &Instruction {
                &body.instructions[body.temps[s.resolve(v).index as usize].def as usize]
            };
            let product = def_of(self, def_of(self, inst.ops[0]).ops[0]);
            let i64 = Type::scalar(TypeKind::I64);
            let factor = |s: &mut Self, mut v: Value, scratch: Reg| -> Result<Operand, Error> {
                v = s.resolve(v);
                if v.kind == ValueKind::Temp
                    && s.state_.temps_[v.index as usize].flags & TF_ROTATED != 0
                {
                    return s.rm_operand(def_of(s, v).ops[0], i64, scratch);
                }
                if v.kind == ValueKind::Integer {
                    return Ok(Operand::make_imm(s.literal(v).low as i64, 0));
                }
                s.rm_operand(v, i64, scratch)
            };
            let a =
                crate::compat::cpp_try!(factor(self, product.ops[0], self.state_.select_scratch_));
            let mut b =
                crate::compat::cpp_try!(factor(self, product.ops[1], self.state_.emit_scratch_));
            if b.kind != OperandKind::Reg && b.kind != OperandKind::Mem {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.emit_scratch_,
                    b,
                    TypeKind::I64
                ));
                b = Operand::make_reg(self.state_.emit_scratch_);
            }
            if a.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    TypeKind::I64,
                    Operand::make_reg(RAX),
                    a,
                ));
            } else {
                crate::compat::cpp_try!(self.load_into(RAX, a, TypeKind::I64));
            }
            crate::compat::cpp_try!(self.emit1(
                if self.state_.high_product_[inst.result as usize] == 1 {
                    Op::MulWide
                } else {
                    Op::ImulWide
                },
                TypeKind::I64,
                b,
            ));
            let d = crate::compat::cpp_try!(self.result_reg(inst, RDX, kNoReg, 0));
            crate::compat::cpp_try!(self.load_into(d, Operand::make_reg(RDX), TypeKind::I64,));
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_convert(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            if self.state_.level_ >= 1
                && inst.result != kNoId
                && self.state_.high_product_[inst.result as usize] != 0
            {
                crate::compat::cpp_try!(self.emit_high_product(inst));
                return Ok(());
            }
            let op = ConvertOp(inst.sub);
            let source = convert_source_type(inst);
            let st = source.kind();
            let dt = inst.r#type.kind();
            if op == ConvertOp::SExt || op == ConvertOp::ZExt || op == ConvertOp::Trunc {
                if dt == TypeKind::I128 {
                    let mut src = crate::compat::cpp_try!(self.reg_operand(
                        inst.ops[0],
                        source,
                        self.state_.emit_scratch_,
                    ));
                    if (op == ConvertOp::ZExt && signed_narrow(st))
                        || (op == ConvertOp::SExt && unsigned_narrow(st))
                    {
                        crate::compat::cpp_try!(self.load_into(
                            self.state_.emit_scratch_,
                            src,
                            TypeKind::I64,
                        ));
                        crate::compat::cpp_try!(
                            self.normalize(self.state_.emit_scratch_, flip_sign(st))
                        );
                        src = Operand::make_reg(self.state_.emit_scratch_);
                    }
                    let result = crate::compat::cpp_try!(self.memory_result(inst));
                    let mir =
                        crate::compat::cpp_try!(self.emit2(Op::Wide, TypeKind::I128, result, src,));
                    mir.sub = if op == ConvertOp::ZExt || st == TypeKind::I1 {
                        WideOp::ZExt
                    } else {
                        WideOp::SExt
                    }
                    .0;
                    return Ok(());
                }
                if st == TypeKind::I128 {
                    let src = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        source,
                        self.state_.select_scratch_,
                    ));
                    let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                    if src.kind == OperandKind::Mem {
                        crate::compat::cpp_try!(self.emit2(
                            Op::Load,
                            dt,
                            Operand::make_reg(d),
                            src,
                        ));
                        if dt == TypeKind::I1 {
                            crate::compat::cpp_try!(self.normalize(d, dt));
                        }
                    } else {
                        crate::compat::cpp_try!(self.load_into(
                            d,
                            Operand::make_imm(src.imm, 0),
                            TypeKind::I64,
                        ));
                        crate::compat::cpp_try!(self.normalize(d, dt));
                    }
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    return Ok(());
                }
                crate::compat::cpp_try!(self.emit_int_convert(inst));
                return Ok(());
            }
            let kind: ConvKind;
            if st == TypeKind::F80 || dt == TypeKind::F80 {
                self.state_.needs_scratch_area_ = true;
            }
            match op {
                ConvertOp::SIToFP | ConvertOp::UIToFP => {
                    if st == TypeKind::I128 {
                        let wide = crate::compat::cpp_try!(self.rm_operand(
                            inst.ops[0],
                            source,
                            self.state_.select_scratch_,
                        ));
                        kind = if op == ConvertOp::UIToFP {
                            ConvKind::UIToFP
                        } else {
                            ConvKind::SIToFP
                        };
                        if dt == TypeKind::F80 {
                            let result = crate::compat::cpp_try!(self.memory_result(inst));
                            let mir =
                                crate::compat::cpp_try!(self.emit2(Op::Convert, st, result, wide,));
                            mir.type2 = dt;
                            mir.sub = kind.0;
                            return Ok(());
                        }
                        let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                        let mir = crate::compat::cpp_try!(self.emit2(
                            Op::Convert,
                            st,
                            Operand::make_reg(d),
                            wide,
                        ));
                        mir.type2 = dt;
                        mir.sub = kind.0;
                        crate::compat::cpp_try!(self.finish_result(inst, d));
                        return Ok(());
                    }
                    let mut src = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        source,
                        self.state_.emit_scratch_,
                    ));
                    let adjust = (op == ConvertOp::SIToFP && unsigned_narrow(st))
                        || (op == ConvertOp::UIToFP && signed_narrow(st));
                    src = crate::compat::cpp_try!(self.integer_conversion_source(src, st, adjust));
                    kind = if op == ConvertOp::UIToFP && bits_of(st) == 64 {
                        ConvKind::UIToFP
                    } else {
                        ConvKind::SIToFP
                    };
                    if dt == TypeKind::F80 {
                        let result = crate::compat::cpp_try!(self.memory_result(inst));
                        let mir =
                            crate::compat::cpp_try!(self.emit2(Op::Convert, st, result, src,));
                        mir.type2 = dt;
                        mir.sub = kind.0;
                        return Ok(());
                    }
                    let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                    let mir = crate::compat::cpp_try!(self.emit2(
                        Op::Convert,
                        st,
                        Operand::make_reg(d),
                        src,
                    ));
                    mir.type2 = dt;
                    mir.sub = kind.0;
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    Ok(())
                }
                ConvertOp::FPToSI | ConvertOp::FPToUI => {
                    let src = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        source,
                        self.state_.select_scratch_,
                    ));
                    if dt == TypeKind::I128 {
                        let result = crate::compat::cpp_try!(self.memory_result(inst));
                        let mir =
                            crate::compat::cpp_try!(self.emit2(Op::Convert, st, result, src,));
                        mir.type2 = dt;
                        mir.sub = if op == ConvertOp::FPToUI {
                            ConvKind::FPToUI
                        } else {
                            ConvKind::FPToSI
                        }
                        .0;
                        return Ok(());
                    }
                    kind = if op == ConvertOp::FPToUI && bits_of(dt) == 64 {
                        ConvKind::FPToUI
                    } else {
                        ConvKind::FPToSI
                    };
                    let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                    let mir = crate::compat::cpp_try!(self.emit2(
                        Op::Convert,
                        st,
                        Operand::make_reg(d),
                        src,
                    ));
                    mir.type2 = dt;
                    mir.sub = kind.0;
                    crate::compat::cpp_try!(self.normalize(d, dt));
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    Ok(())
                }
                ConvertOp::FPExt | ConvertOp::FPTrunc => {
                    let src = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        source,
                        self.state_.select_scratch_,
                    ));
                    kind = if op == ConvertOp::FPExt {
                        ConvKind::FPExt
                    } else {
                        ConvKind::FPTrunc
                    };
                    if dt == TypeKind::F80 {
                        let result = crate::compat::cpp_try!(self.memory_result(inst));
                        let mir =
                            crate::compat::cpp_try!(self.emit2(Op::Convert, st, result, src,));
                        mir.type2 = dt;
                        mir.sub = kind.0;
                        return Ok(());
                    }
                    let d = crate::compat::cpp_try!(self.result_reg(
                        inst,
                        if st == TypeKind::F80 {
                            kNoReg
                        } else {
                            self.dying_reg(inst.ops[0])
                        },
                        kNoReg,
                        0,
                    ));
                    let mir = crate::compat::cpp_try!(self.emit2(
                        Op::Convert,
                        st,
                        Operand::make_reg(d),
                        src,
                    ));
                    mir.type2 = dt;
                    mir.sub = kind.0;
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    Ok(())
                }
                _ => Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"unsupported conversion",
                    InternalError::kNoLocation,
                ))
                .into()),
            }
        }
    }

    fn integer_conversion_source(
        &mut self,
        mut src: Operand,
        st: TypeKind,
        adjust: bool,
    ) -> Result<Operand, Error> {
        if src.kind != OperandKind::Reg || adjust {
            if src.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    if st == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        st
                    },
                    Operand::make_reg(self.state_.emit_scratch_),
                    src,
                ));
            } else {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.emit_scratch_,
                    src,
                    TypeKind::I64,
                ));
            }
            if adjust {
                crate::compat::cpp_try!(self.normalize(self.state_.emit_scratch_, flip_sign(st)));
            }
            src = Operand::make_reg(self.state_.emit_scratch_);
        }

        Ok(src)
    }
}
