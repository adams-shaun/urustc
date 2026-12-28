//! The checks `mem::zeroed`, `mem::uninitialized` and
//! `MaybeUninit::assume_init` make of their type: `assert_inhabited`,
//! `assert_zero_valid` and `assert_mem_uninitialized_valid`.
//!
//! Each is decided when the call is lowered, for the instance's concrete
//! type. A type that passes needs no code. For another the call is one of
//! core's `panic_nounwind`, whose message names the type, and in a constant
//! an error.
//!
//! The rule is rustc's lax one (`check_validity_requirement_lax`): an
//! array's elements, a union's fields and the fields of an enum with a tag
//! are not looked at.

use super::Lower;
use super::consteval::{EResult, Stop};
use super::func::Frame;
use crate::lowered::{Term, Ty};
use crate::names::NONE;
use crate::types::ty::{self, TyId, TyKind};

const UNINHABITED: &str = "attempted to instantiate an uninhabited type";
const ZEROED: &str = "attempted to zero-initialize a type that zeros are invalid for";
const UNINITIALIZED: &str = "attempted to leave a type uninitialized that this is invalid for";

/// Why a type fails its check.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum InitFault {
    Uninhabited,
    Zeroed,
    Uninitialized,
}

/// Whether intrinsic `name` is one of the checks.
pub(super) fn is_init_check(name: &str) -> bool {
    matches!(
        name,
        "assert_inhabited" | "assert_zero_valid" | "assert_mem_uninitialized_valid"
    )
}

impl Lower<'_> {
    /// Why check `name` of type `t` fails, if it does.
    fn init_fault(&self, name: &str, t: TyId) -> Option<InitFault> {
        if !self.typed.layouts.get(t).is_inhabited() {
            return Some(InitFault::Uninhabited);
        }
        let (fill, fault) = match name {
            "assert_zero_valid" => (0, InitFault::Zeroed),
            // Memory is taken to be filled with ones, which many programs
            // of old relied on.
            "assert_mem_uninitialized_valid" => (1, InitFault::Uninitialized),
            _ => return None,
        };
        (!self.init_valid(t, fill)).then_some(fault)
    }

    /// Check `name` of type `t` in a constant.
    pub(super) fn const_init_check(&self, name: &str, t: TyId) -> EResult<()> {
        Err(Stop::Fault(match self.init_fault(name, t) {
            None => return Ok(()),
            Some(InitFault::Uninhabited) => UNINHABITED,
            Some(InitFault::Zeroed) => ZEROED,
            Some(InitFault::Uninitialized) => UNINITIALIZED,
        }))
    }

    /// The code of check `name` of type `t`.
    pub(super) fn init_check(&mut self, frame: Frame, name: &str, t: TyId) {
        let Some(fault) = self.init_fault(name, t) else {
            return;
        };
        let name = super::typename::message_type_name(self.k, self.typed, t);
        let message = match fault {
            InitFault::Uninhabited => {
                format!("attempted to instantiate uninhabited type `{name}`")
            }
            InitFault::Zeroed => {
                format!("attempted to zero-initialize type `{name}`, which is invalid")
            }
            InitFault::Uninitialized => {
                format!("attempted to leave type `{name}` uninitialized, which is invalid")
            }
        };
        self.message_panic(frame, message.as_bytes());
        self.terminate(Term::Unreachable);
        let next = self.label();
        self.start(next);
    }

    /// Whether memory of type `t` whose bytes are all `fill`, 0 or 1, is
    /// taken for a valid value.
    fn init_valid(&self, t: TyId, fill: u8) -> bool {
        let (types, layouts) = (&self.typed.types, &self.typed.layouts);
        let layout = layouts.get(t);
        if !layout.is_inhabited() {
            return false;
        }
        match types.kind(t) {
            TyKind::Reference { referent, .. } => fill != 0 && self.dangles(referent),
            TyKind::Pattern { base, .. } => {
                self.scalar_valid(t, fill) && self.init_valid(base, fill)
            }
            // An enum with a tag, whose fields are not looked at.
            TyKind::Adt { .. } if self.only_variant(t).is_none() => self.tag_valid(t, fill),
            TyKind::Adt { .. } | TyKind::Tuple(_) | TyKind::Closure { .. } => {
                // A `Box` is a reference to its referent here.
                let boxed = self.boxed(t);
                boxed.is_none_or(|boxed| fill != 0 && self.dangles(boxed))
                    && match self.vector_shape(t) {
                        Some((lane, count)) => count == 0 || self.init_valid(lane, fill),
                        None => (self.only_variant(t).into_iter().flatten())
                            .all(|(field, _)| self.init_valid(field, fill)),
                    }
            }
            _ => self.scalar_valid(t, fill),
        }
    }

    /// Whether scalar type `t`, looked at alone, has the value whose bytes
    /// are all `fill`.
    fn scalar_valid(&self, t: TyId, fill: u8) -> bool {
        let types = &self.typed.types;
        match types.kind(t) {
            TyKind::Prim(_) => t != ty::CHAR || char::from_u32(filled(4, fill) as u32).is_some(),
            TyKind::Pattern { base, pat } => match pat {
                ty::NOT_NULL => fill != 0,
                _ => types.pattern_has(pat, filled(self.typed.layouts.get(base).size, fill)),
            },
            // A pointer to an object has a vtable's address, a reference.
            TyKind::Pointer { pointee, .. } => {
                types.is_thin(pointee) || self.meta_ty(pointee) != Ty::Ptr
            }
            TyKind::Reference { .. } | TyKind::Function { .. } => fill != 0,
            _ => true,
        }
    }

    /// The types and offsets of the fields of `t`'s one variant with values;
    /// `None` for an enum with a tag, and a union has no fields here.
    fn only_variant(&self, t: TyId) -> Option<Vec<(TyId, u64)>> {
        let (types, adts, layouts) = (&self.typed.types, &self.typed.adts, &self.typed.layouts);
        let variant = match adts.of_ty(types, t).map(|a| &adts.adts[a as usize]) {
            Some(a) if a.is_union => return Some(Vec::new()),
            Some(a) if a.is_enum => match layouts.carrier(t) {
                Some(carrier) if !carrier.is_sole() => return None,
                None if layouts.get(t).tag != NONE => return None,
                carrier => carrier.map_or(0, |c| c.payload),
            },
            _ => 0,
        };
        Some(self.fields_at(t, variant))
    }

    /// The types and offsets of the fields of variant `variant` of `t`, or of
    /// tuple or closure `t`.
    fn fields_at(&self, t: TyId, variant: u32) -> Vec<(TyId, u64)> {
        let (types, adts, layouts) = (&self.typed.types, &self.typed.adts, &self.typed.layouts);
        let Some(a) = adts.of_ty(types, t).map(|a| &adts.adts[a as usize]) else {
            let fields = self.product_fields(t).unwrap_or_default();
            return (fields.into_iter().zip(0..))
                .map(|(field, i)| (field, layouts.offset(t, i)))
                .collect();
        };
        let v = a.first + variant;
        let first = adts.variants[v as usize].first - adts.variants[a.first as usize].first;
        (adts.variant_fields(v).iter().zip(first..))
            .map(|(field, i)| {
                let ty = types.find_erased(field.ty).unwrap_or(field.ty);
                (ty, layouts.offset(t, i))
            })
            .collect()
    }

    /// Whether every address is one of a `t`: it has no bytes but an
    /// unsized tail's, any alignment does, and it is no object.
    fn dangles(&self, t: TyId) -> bool {
        let (types, layouts) = (&self.typed.types, &self.typed.layouts);
        let layout = layouts.get(t);
        if types.is_thin(t) {
            return layout.size == 0 && layout.align <= 1;
        }
        match types.kind(t) {
            TyKind::Slice(elem) => layouts.get(elem).align <= 1,
            TyKind::Dynamic { .. } => false,
            _ if t == ty::STR => true,
            _ => (self.product_fields(t)).is_some_and(|fields| {
                let last = fields.len() as u32 - 1;
                layout.align <= 1
                    && layouts.offset(t, last) == 0
                    && self.dangles(fields[last as usize])
            }),
        }
    }

    /// Whether the tag of enum `t` may be `fill` in each byte.
    fn tag_valid(&self, t: TyId, fill: u8) -> bool {
        let (types, adts, layouts) = (&self.typed.types, &self.typed.adts, &self.typed.layouts);
        let layout = layouts.get(t);
        let Some(a) = adts.of_ty(types, t).map(|a| &adts.adts[a as usize]) else {
            return true;
        };
        let size = layouts.get(layout.tag).size;
        let bits = filled(size, fill);
        if let Some(carrier) = layouts.carrier(t) {
            // One of the values that name the other variants, or one of the
            // field's that they were taken from.
            let other = bits.wrapping_sub(carrier.start) & super::consteval::mask(size as u32);
            return other < u128::from(carrier.others)
                || (self.fields_at(t, carrier.payload).into_iter())
                    .all(|(field, at)| self.part_valid((field, at), layout.tag_offset, fill));
        }
        // The tag's range is that from its least to its greatest value.
        let signed = ty::as_int(layout.tag).is_some_and(|int| int.is_signed());
        let shift = 128 - 8 * size as u32;
        let order = |value: u128| match signed {
            true => (value << shift).cast_signed() >> shift,
            false => (value << shift >> shift).cast_signed(),
        };
        let discrs = &adts.discrs[a.first as usize..(a.first + a.count) as usize];
        let values = discrs.iter().map(|&d| order(d));
        let range = values.clone().min()..=values.max();
        range.contains(&Some(order(bits)))
    }

    /// Whether the scalar at offset `at` may be `fill` in each byte, unless
    /// it is outside the part of type `t` at `start`.
    fn part_valid(&self, (t, start): (TyId, u64), at: u32, fill: u8) -> bool {
        let (types, layouts) = (&self.typed.types, &self.typed.layouts);
        let layout = layouts.get(t);
        if !(start..start + layout.size).contains(&u64::from(at)) {
            return true;
        }
        match types.kind(t) {
            TyKind::Adt { .. } | TyKind::Tuple(_) | TyKind::Closure { .. } => {
                let fields = match self.only_variant(t) {
                    Some(fields) => fields,
                    None if start + u64::from(layout.tag_offset) == u64::from(at) => {
                        return self.tag_valid(t, fill);
                    }
                    None => layouts
                        .carrier(t)
                        .map(|c| self.fields_at(t, c.payload))
                        .unwrap_or_default(),
                };
                (fields.into_iter())
                    .all(|(field, offset)| self.part_valid((field, start + offset), at, fill))
            }
            TyKind::Array { elem, .. } => {
                let stride = layouts.get(elem).size;
                let into = (u64::from(at) - start) / stride * stride;
                self.part_valid((elem, start + into), at, fill)
            }
            _ => self.scalar_valid(t, fill),
        }
    }
}

/// `size` bytes of `fill`.
fn filled(size: u64, fill: u8) -> u128 {
    (0..size.min(16)).fold(0, |bits, _| bits << 8 | u128::from(fill))
}
