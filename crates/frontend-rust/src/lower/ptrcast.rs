//! Pointer casts ([`crate::types::ptrcast`]): a thin pointer is its
//! address operand, a wide one the 16-byte pointer/length object of a
//! slice or `str` reference ([`super::wide`]).
//!
//! The reference's lowering: a wide pointer cast to a thin one is the
//! operand object's address word alone (a cast to a wide one is
//! [`Lower::wide_cast`]'s). A pointer becomes an integer through an `i64`
//! copy, then the integer cast; an integer becomes a pointer through the
//! `i64` cast, then a `ptr` copy. A function item is its address.

use super::aggr::{Addr, At};
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::literal::IntTy;
use crate::lowered::{Operand, Ty};
use crate::types::CastKind;
use crate::types::ty::{self, TyId, TyKind};

impl Lower<'_> {
    /// Cast `operand` of kind `kind` to thin `t` (a wide target is
    /// [`Lower::wide_cast`]'s): its operand.
    pub(super) fn pointer_cast(
        &mut self,
        frame: Frame,
        operand: u32,
        t: TyId,
        kind: CastKind,
        node: u32,
    ) -> LResult<Option<Operand>> {
        let source = self.b.values[frame.values + operand as usize].ty;
        if self.is_wide(source) {
            let slot = self.f.val_slots[operand as usize];
            let at = At {
                addr: Addr::Slot(slot),
                align: self.word_align(),
            };
            let address = self.load_at(frame, Ty::Ptr, at);
            return Ok(Some(match kind {
                // A clause assumes the pointee to be sized
                // ([`Lower::assumed_thin`]).
                CastKind::PointerToInteger => self.copy(self.word, address),
                _ => address,
            }));
        }
        let a = match self.typed.types.kind(source) {
            TyKind::FnItem { .. } => self.reify(frame, operand, node)?,
            _ => self.operand(frame, operand, node)?,
        };
        Ok(Some(match kind {
            CastKind::PointerToInteger => {
                let Some(to) = self.scalar_ty(frame, t, node)? else {
                    return Err(self.error(frame, node, UNSUPPORTED));
                };
                let bits = self.copy(self.word, a);
                self.resize(self.word, false, to, bits)
            }
            CastKind::IntegerToPointer => {
                let Some(from) = self.scalar_ty(frame, source, node)? else {
                    return Err(self.error(frame, node, UNSUPPORTED));
                };
                let signed = ty::as_int(source).is_some_and(IntTy::is_signed);
                let bits = self.resize(from, signed, self.word, a);
                self.copy(Ty::Ptr, bits)
            }
            _ => a,
        }))
    }

    /// Cast `inner` to a pointer that is thin only because a clause that
    /// can't hold sizes its pointee (`where [&'a u8]: Sized`). Nothing can
    /// call the function, so any metadata does.
    pub(super) fn assumed_thin(
        &mut self,
        frame: Frame,
        value: u32,
        (inner, kind): (u32, CastKind),
        node: u32,
    ) -> LResult<Option<Operand>> {
        if self.is_wide(self.b.values[frame.values + inner as usize].ty) {
            return self.wide_cast(frame, value, inner, node);
        }
        let t = self.b.values[frame.values + value as usize].ty;
        if let Some(address) = self.pointer_cast(frame, inner, t, kind, node)? {
            let len = self.p.int(0);
            self.f.val_slots[value as usize] = self.wide(frame, address, len);
        }
        Ok(None)
    }
}
