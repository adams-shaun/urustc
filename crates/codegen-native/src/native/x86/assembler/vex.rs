//! The VEX forms of the SSE instructions, for a processor that has AVX.
//!
//! An SSE instruction reads its destination or merges into it. Its VEX form
//! names that operand separately, clears the bits above it and takes memory
//! operands at any address. Mixing the two forms costs time while the upper
//! halves are in use, so a function has either one or the other.

use crate::assembler_h::{AssemblerCore, CodeSink, RM};
use crate::emitter_cpp::Error;
use crate::registers_h::{Reg, XMM0, kNoReg};

/// Values of `word_mode_` in 64-bit code.
pub(crate) const kLegacySse: u8 = 64;
pub(crate) const kVex: u8 = 65;
/// Vector instructions work on 32 bytes.
pub(crate) const kVexWide: u8 = 66;

/// What the additional operand of a VEX instruction names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Extra {
    /// The SSE form has no counterpart.
    Unencodable,
    /// The instruction reads only its source.
    Unused,
    /// The operand that the SSE form overwrites.
    Destination,
    /// The register that the SSE form shifts in place.
    Shifted,
    /// Two operands as above, and a mask in xmm0 that the VEX form names.
    Mask,
}

fn extra_operand(prefix: u8, opcode: u32, rm: &RM) -> Extra {
    let scalar = matches!(prefix, 0xf2 | 0xf3);
    let used = |used: bool| match used {
        true => Extra::Destination,
        false => Extra::Unused,
    };
    let low = opcode as u8;
    match opcode >> 8 {
        0x0f => match low {
            0x10 | 0x11 => used(scalar && rm.is_reg),
            0x12 | 0x16 => used(!scalar),
            0x13 | 0x17 | 0x28 | 0x29 | 0x2b..=0x2f | 0x50 | 0x5b => Extra::Unused,
            0x51..=0x53 | 0x5a => used(scalar),
            0x14 | 0x15 | 0x2a | 0x54..=0x59 | 0x5c..=0x6d => Extra::Destination,
            0x6e..=0x70 | 0x7e | 0x7f | 0xc5 => Extra::Unused,
            0x71..=0x73 => Extra::Shifted,
            0x74..=0x76 | 0x7c | 0x7d | 0xc2 | 0xc4 | 0xc6 => Extra::Destination,
            0xd6 | 0xd7 | 0xe6 | 0xe7 | 0xf0 | 0xf7 => Extra::Unused,
            0xd0..=0xfe => Extra::Destination,
            _ => Extra::Unencodable,
        },
        0x0f38 => match low {
            0x10 | 0x14 | 0x15 => Extra::Mask,
            0x17 | 0x1c..=0x1e | 0x20..=0x25 | 0x2a | 0x30..=0x35 | 0x41 | 0xdb => Extra::Unused,
            0x00..=0x0b | 0x28 | 0x29 | 0x2b | 0x37..=0x40 | 0xcf | 0xdc..=0xdf => {
                Extra::Destination
            }
            _ => Extra::Unencodable,
        },
        0x0f3a => match low {
            0x08 | 0x09 | 0x14..=0x17 | 0x60..=0x63 | 0xdf => Extra::Unused,
            0x0a..=0x0f | 0x20..=0x22 | 0x40..=0x44 | 0xce | 0xcf => Extra::Destination,
            _ => Extra::Unencodable,
        },
        _ => Extra::Unencodable,
    }
}

impl<S: CodeSink> AssemblerCore<S> {
    /// Whether SSE instructions are to be written in their VEX forms.
    #[inline(always)]
    pub(crate) fn vex(&self) -> bool {
        self.word_mode_ >= kVex
    }

    /// Writes the VEX form of an SSE instruction if it has one. `second` is
    /// the operand that the SSE form finds in its destination, `kNoReg` for
    /// the destination itself. The destination of a shift by a constant is
    /// `rm`.
    pub(crate) fn vex_op(
        &mut self,
        (prefix, wide, opcode): (u8, bool, u32),
        reg: u32,
        second: Reg,
        rm: &RM,
        imm_bytes: u32,
    ) -> Result<bool, Error> {
        let extra = extra_operand(prefix, opcode, rm);
        let (mut map, mut byte) = match opcode >> 8 {
            0x0f => (1, opcode as u8),
            0x0f38 => (2, opcode as u8),
            _ => (3, opcode as u8),
        };
        let named = match (extra, second) {
            (Extra::Unencodable, _) => return Ok(false),
            (Extra::Unused, _) => 0,
            (Extra::Shifted, _) => rm.reg & 15,
            (_, kNoReg) => reg as Reg & 15,
            (_, second) => second & 15,
        };
        if extra == Extra::Mask {
            map = 3;
            byte = match byte {
                0x10 => 0x4c,
                0x14 => 0x4a,
                _ => 0x4b,
            };
        }
        let after = imm_bytes + u32::from(extra == Extra::Mask);
        let mut target = *rm;
        if extra == Extra::Shifted && second != kNoReg {
            target.reg = second;
        }
        self.vex_prefix(prefix, wide, map, reg, named, &target)?;
        self.byte(byte)?;
        self.register_or_memory(reg, &target, after)?;
        if extra == Extra::Mask {
            self.byte(0)?;
        }
        Ok(true)
    }

    /// The two or three bytes in front of the opcode. The register
    /// extensions and the additional register are stored inverted.
    pub(crate) fn vex_prefix(
        &mut self,
        prefix: u8,
        wide: bool,
        map: u8,
        reg: u32,
        named: Reg,
        rm: &RM,
    ) -> Result<(), Error> {
        let extended = |r: Reg| r != kNoReg && r & 8 != 0;
        let (index, base) = match rm.is_reg {
            true => (false, extended(rm.reg)),
            false => (extended(rm.index), extended(rm.base)),
        };
        let field = |set: bool, bit: u8| if set { 0 } else { bit };
        let last = ((!named & 15) << 3)
            | (u8::from(self.word_mode_ == kVexWide) << 2)
            | match prefix {
                0x66 => 1,
                0xf3 => 2,
                0xf2 => 3,
                _ => 0,
            };
        let first = field(reg & 8 != 0, 0x80);
        if map == 1 && !wide && !index && !base {
            self.byte(0xc5)?;
            self.byte(first | last)?;
            return Ok(());
        }
        self.byte(0xc4)?;
        self.byte(first | field(index, 0x40) | field(base, 0x20) | map)?;
        self.byte((u8::from(wide) << 7) | last)?;
        Ok(())
    }

    /// Runs `write` with vector instructions that work on 32 bytes.
    pub(crate) fn with_wide<R>(&mut self, write: impl FnOnce(&mut Self) -> R) -> R {
        let mode = std::mem::replace(&mut self.word_mode_, kVexWide);
        let result = write(self);
        self.word_mode_ = mode;
        result
    }

    /// `vinserti128 to, low, high, 1`: two halves joined.
    pub(crate) fn join_halves(&mut self, to: Reg, low: Reg, high: &RM) -> Result<(), Error> {
        self.halves(0x38, to, low, high)?;
        self.byte(1)?;
        Ok(())
    }

    /// `vextracti128 to, from, 1`.
    pub(crate) fn upper_half(&mut self, to: Reg, from: Reg) -> Result<(), Error> {
        self.halves(0x39, from, XMM0, &RM::r(to))?;
        self.byte(1)?;
        Ok(())
    }

    /// `vperm2i128 to, a, b, choice`.
    pub(crate) fn choose_halves(
        &mut self,
        to: Reg,
        a: Reg,
        b: &RM,
        choice: u8,
    ) -> Result<(), Error> {
        self.halves(0x46, to, a, b)?;
        self.byte(choice)?;
        Ok(())
    }

    fn halves(&mut self, opcode: u8, reg: Reg, named: Reg, rm: &RM) -> Result<(), Error> {
        self.with_wide(|asm| {
            let reg = u32::from(reg & 15);
            asm.vex_prefix(0x66, false, 3, reg, named & 15, rm)?;
            asm.byte(opcode)?;
            asm.register_or_memory(reg, rm, 1)
        })
    }

    /// `vzeroupper`: what runs next may use SSE instructions.
    pub(crate) fn clear_upper_halves(&mut self) -> Result<(), Error> {
        for byte in [0xc5, 0xf8, 0x77] {
            self.byte(byte)?;
        }
        Ok(())
    }

    /// A BMI1 or BMI2 `VEX.LZ.0F38` integer instruction (`blsr`, `blsi`,
    /// `andn`, `shlx`, `shrx`, `sarx`).
    pub(crate) fn bmi(
        &mut self,
        prefix: u8,
        wide: bool,
        opcode: u8,
        reg: u32,
        vvvv: Reg,
        rm: &RM,
    ) -> Result<(), Error> {
        let extended = |r: Reg| r != kNoReg && r & 8 != 0;
        let (index, base) = match rm.is_reg {
            true => (false, extended(rm.reg)),
            false => (extended(rm.index), extended(rm.base)),
        };
        let field = |set: bool, bit: u8| if set { 0 } else { bit };
        let pp = match prefix {
            0x66 => 1,
            0xf3 => 2,
            0xf2 => 3,
            _ => 0,
        };
        self.byte(0xc4)?;
        self.byte(field(reg & 8 != 0, 0x80) | field(index, 0x40) | field(base, 0x20) | 2)?;
        self.byte((u8::from(wide) << 7) | ((!vvvv & 15) << 3) | pp)?;
        self.byte(opcode)?;
        self.register_or_memory(reg, rm, 0)
    }

    /// `vmovdqu64 zmm, [rm]` (`EVEX.512.F3.0F.W1 6F /r`).
    pub(crate) fn evex_load_zmm(&mut self, dst: Reg, src: &RM) -> Result<(), Error> {
        self.evex_zmm(0xf3, true, 0x6f, dst & 15, 0, src)
    }

    /// `vmovdqu64 [rm], zmm` (`EVEX.512.F3.0F.W1 7F /r`).
    pub(crate) fn evex_store_zmm(&mut self, dst: &RM, src: Reg) -> Result<(), Error> {
        self.evex_zmm(0xf3, true, 0x7f, src & 15, 0, dst)
    }

    /// `vpxord zmm, zmm, zmm` (`EVEX.512.66.0F.W0 EF /r`).
    pub(crate) fn evex_zero_zmm(&mut self, reg: Reg) -> Result<(), Error> {
        let z = reg & 15;
        self.evex_zmm(0x66, false, 0xef, z, z, &RM::r(z))
    }

    fn evex_zmm(
        &mut self,
        prefix: u8,
        wide: bool,
        opcode: u8,
        reg: Reg,
        vvvv: Reg,
        rm: &RM,
    ) -> Result<(), Error> {
        use crate::assembler_h::{fits_i8, kNoLabel};
        let extended = |r: Reg| r != kNoReg && r & 8 != 0;
        let (index, base) = match rm.is_reg {
            true => (false, extended(rm.reg)),
            false => (extended(rm.index), extended(rm.base)),
        };
        let field = |set: bool, bit: u8| if set { 0 } else { bit };
        let pp = match prefix {
            0x66 => 1,
            0xf3 => 2,
            0xf2 => 3,
            _ => 0,
        };
        self.byte(0x62)?;
        self.byte(field(reg & 8 != 0, 0x80) | field(index, 0x40) | field(base, 0x20) | 0x11)?;
        self.byte((u8::from(wide) << 7) | ((!vvvv & 15) << 3) | 4 | pp)?;
        self.byte(0x48)?;
        self.byte(opcode)?;
        if rm.is_reg
            || rm.ip_relative
            || rm.label != kNoLabel
            || rm.absolute_symbol
            || rm.base == kNoReg
        {
            let mut low = *rm;
            if low.is_reg {
                low.reg &= 7;
            }
            return self.register_or_memory(u32::from(reg & 7), &low, 0);
        }
        let r = u32::from(reg & 7) << 3;
        let b = u32::from(rm.base & 7);
        let mode = if rm.disp == 0 && b != 5 {
            0
        } else if rm.disp % 64 == 0 && fits_i8(rm.disp / 64) {
            1
        } else {
            2
        };
        if rm.index != kNoReg || b == 4 {
            let idx = u32::from(if rm.index == kNoReg { 4 } else { rm.index & 7 });
            let s = match rm.scale {
                8 => 3,
                4 => 2,
                2 => 1,
                _ => 0,
            };
            self.byte(((mode << 6) | r | 4) as u8)?;
            self.byte(((s << 6) | (idx << 3) | b) as u8)?;
        } else {
            self.byte(((mode << 6) | r | b) as u8)?;
        }
        if mode == 1 {
            self.imm(rm.disp / 64, 1)?;
        } else if mode == 2 {
            self.imm(rm.disp, 4)?;
        }
        Ok(())
    }
}
