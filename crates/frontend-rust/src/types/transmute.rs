//! Static size and representation checking for `transmute` intrinsic uses
//! (rustc E0512).
//!
//! Checked once after body typing and layout computation ([`Cx::check_transmutes`])
//! for every use of the declared `transmute` intrinsic, including uncalled
//! generic functions and unevaluated branches. `transmute_unchecked` is not
//! checked here.
//!
//! Two types are compatible when their normalized, region-erased forms are
//! identical, when both reduce to known concrete byte sizes that are equal, or
//! when both reduce to pointer skeletons whose pointees share the same open
//! (`?Sized`) storage tail (for example `*const T`, `&T`, `NonNull<T>`,
//! `Box<T>`, `Pin<&T>`, `Option<&T>`, and `*const TransparentWrap<T>`).

use super::Cx;
use super::TResult;
use super::compactlayout::{self, Order, Part, Stated};
use super::layout::{GENERIC, Layouts, Niche, UNSIZED, enum_tag, prim_size};
use super::niche::{NicheKind, range_niche};
use super::tails::{relaxed_assoc, sized_param};
use super::traits::TraitRef;
use super::ty::{self, List, Subst, TyId, TyKind};
use crate::names::{FxSet, NONE};
use crate::syntax::NodeId;

/// A `transmute` between types of different sizes or dependently-sized types
/// (rustc E0512).
pub const TRANSMUTE_SIZES: &str =
    "cannot transmute between types of different sizes, or dependently-sized types";

/// Deepest aggregate/compound nesting a skeleton query follows.
const SKELETON_DEPTH: u32 = 64;
/// Deepest storage tail walk for a pointer pointee.
const TAIL_DEPTH: u32 = 128;

/// One recorded use of the `transmute` intrinsic.
#[derive(Clone, Copy, Debug)]
pub(super) struct TransmuteUse {
    pub owner: u32,
    pub file: u32,
    pub node: u32,
    pub src: TyId,
    pub dst: TyId,
}

/// Statically known layout of a concrete or parameter-independent type.
#[derive(Clone, Copy, Debug)]
struct KnownLay {
    size: u64,
    align: u64,
    inhabited: bool,
    niche: Option<Niche>,
}

impl KnownLay {
    fn plain(size: u64, align: u64, inhabited: bool) -> KnownLay {
        KnownLay {
            size,
            align: align.max(1),
            inhabited,
            niche: None,
        }
    }

    fn as_part(self) -> Part {
        Part {
            size: self.size,
            align: self.align.max(1),
            niche: self.niche,
            never: self.size == 0 && !self.inhabited,
        }
    }

    fn is_unit_zst(self) -> bool {
        self.size == 0 && self.align <= 1 && self.inhabited
    }
}

/// Static size skeleton of a transmute source or destination type.
#[derive(Clone, Copy, Debug)]
enum Skeleton {
    /// Known concrete layout (size, alignment, inhabitation and niche).
    Known(KnownLay),
    /// A pointer (or single-pointer wrapper / nullable enum around one) whose
    /// pointee ends in an open (`?Sized`) storage tail. `wide_niche` records
    /// whether a nullable two-variant enum around this type can reuse its null
    /// niche without adding a tag.
    Pointer { tail: TyId, wide_niche: bool },
}

/// Classification of a pointer pointee's storage tail under an owner's bounds.
#[derive(Clone, Copy, Debug)]
enum PointerTail {
    Thin,
    Wide,
    Open(TyId),
}

fn make_niche(width: u8, kind: NicheKind, tag: TyId, compact: bool) -> Option<Niche> {
    let kind = match compact {
        true => kind.compact(width)?,
        false => kind,
    };
    Some(Niche {
        offset: 0,
        width,
        kind,
        used: 0,
        tag,
    })
}

fn round_up(value: u64, align: u64) -> u64 {
    compactlayout::round_up(value, align)
}

fn single_pointer(fields: &[Skeleton], hide_niche: bool) -> Option<Skeleton> {
    let mut found: Option<(TyId, bool)> = None;
    for &field in fields {
        match field {
            Skeleton::Pointer { tail, wide_niche } => {
                if found.is_some() {
                    return None;
                }
                found = Some((tail, wide_niche));
            }
            Skeleton::Known(lay) if lay.is_unit_zst() => {}
            _ => return None,
        }
    }
    found.map(|(tail, wide_niche)| Skeleton::Pointer {
        tail,
        wide_niche: wide_niche && !hide_niche,
    })
}

impl Cx<'_> {
    /// Whether `def` is the declared `transmute` intrinsic (imported or a
    /// local `no_core` bodiless declaration). `transmute_unchecked` is not.
    pub(super) fn is_transmute_intrinsic(&self, def: u32) -> bool {
        self.transmute_name
            .is_some_and(|name| self.k.defs[def as usize].name == name)
            && (self.k.imported.intrinsic(def) || self.bodiless_intrinsic(def))
    }

    /// Validates the source and destination sizes/skeletons of every recorded
    /// `transmute` use in the crate.
    pub(super) fn check_transmutes(&mut self, layouts: &Layouts) -> TResult<()> {
        if self.transmute_uses.is_empty() {
            return Ok(());
        }
        let uses = std::mem::take(&mut self.transmute_uses);
        let mut passed: FxSet<(u32, TyId, TyId)> = FxSet::default();
        for u in uses {
            if u.src == u.dst || !passed.insert((u.owner, u.src, u.dst)) {
                continue;
            }
            let has_owner =
                u.owner != NONE && (self.is_item_def(u.owner) || self.k.imported.contains(u.owner));
            let env = if has_owner {
                self.assumptions(u.owner)
            } else {
                Vec::new()
            };
            let sized = if has_owner {
                self.sized_params(u.owner)
            } else {
                Vec::new()
            };
            if has_owner {
                self.out.records.enter_body(u.owner);
            }
            let mark = self.out.types.mark();
            let ok = self.transmute_pair_ok(layouts, &env, &sized, u.src, u.dst);
            self.out.types.rollback_grown(mark);
            if has_owner {
                self.out.records.enter_body(NONE);
            }
            if !ok {
                return Err(self.error(u.file, NodeId::from_index(u.node), TRANSMUTE_SIZES));
            }
        }
        Ok(())
    }

    fn transmute_pair_ok(
        &mut self,
        layouts: &Layouts,
        env: &[TraitRef],
        sized: &[u32],
        src: TyId,
        dst: TyId,
    ) -> bool {
        let src = self.norm_erased(env, src);
        let dst = self.norm_erased(env, dst);
        if src == dst {
            return true;
        }
        let Some(left) = self.skeleton(layouts, env, sized, src, 0) else {
            return false;
        };
        let Some(right) = self.skeleton(layouts, env, sized, dst, 0) else {
            return false;
        };
        match (left, right) {
            (Skeleton::Known(a), Skeleton::Known(b)) => a.size == b.size,
            (Skeleton::Pointer { tail: a, .. }, Skeleton::Pointer { tail: b, .. }) => a == b,
            _ => false,
        }
    }

    fn norm_erased(&mut self, env: &[TraitRef], ty: TyId) -> TyId {
        let ty = if self.out.types.has_projections(ty) {
            let signature = std::mem::replace(&mut self.ready.signature, true);
            let normal = self.normalize_assuming(ty, env);
            self.ready.signature = signature;
            normal
        } else {
            ty
        };
        self.out.types.erase_regions(ty)
    }

    fn concrete_known(&self, layouts: &Layouts, ty: TyId) -> Option<KnownLay> {
        let types = &self.out.types;
        if types.has_params(ty) || types.has_projections(ty) {
            return None;
        }
        if let TyKind::Adt { targs, .. } = types.kind(ty)
            && targs != List::EMPTY
            && !self.out.records.inst_of.contains_key(&ty)
        {
            return None;
        }
        let &l = layouts.layouts.get(ty as usize)?;
        if l.align == 0 || l.flags & (GENERIC | UNSIZED) != 0 {
            return None;
        }
        Some(KnownLay {
            size: l.size,
            align: u64::from(l.align),
            inhabited: l.is_inhabited(),
            niche: layouts.niches.get(&ty).copied(),
        })
    }

    fn skeleton(
        &mut self,
        layouts: &Layouts,
        env: &[TraitRef],
        sized: &[u32],
        ty: TyId,
        depth: u32,
    ) -> Option<Skeleton> {
        if depth > SKELETON_DEPTH {
            return None;
        }
        let ty = self.norm_erased(env, ty);
        if let Some(known) = self.concrete_known(layouts, ty) {
            return Some(Skeleton::Known(known));
        }
        let word = self.platform().word();
        match self.out.types.kind(ty) {
            TyKind::Never => Some(Skeleton::Known(KnownLay::plain(0, 1, false))),
            TyKind::Prim(_) if ty == ty::STR => None,
            TyKind::Prim(_) => {
                let size = prim_size(ty, self.platform());
                let niche = match ty {
                    ty::BOOL => make_niche(1, NicheKind::Bool, ty::U8, layouts.compact),
                    ty::CHAR if layouts.compact => {
                        make_niche(4, compactlayout::CHAR, ty::U32, true)
                    }
                    _ => None,
                };
                Some(Skeleton::Known(KnownLay {
                    size,
                    align: size.max(1),
                    inhabited: true,
                    niche,
                }))
            }
            TyKind::Function { .. } => Some(Skeleton::Known(KnownLay {
                size: word,
                align: word,
                inhabited: true,
                niche: make_niche(word as u8, NicheKind::NonZero, ty, layouts.compact),
            })),
            TyKind::FnItem { .. } => Some(Skeleton::Known(KnownLay::plain(0, 1, true))),
            TyKind::Pointer { pointee, .. } => {
                self.pointer_skeleton(layouts, env, sized, pointee, false, ty)
            }
            TyKind::Reference { referent, .. } => {
                self.pointer_skeleton(layouts, env, sized, referent, true, ty)
            }
            TyKind::Pattern { base, pat } => {
                match self.skeleton(layouts, env, sized, base, depth + 1)? {
                    Skeleton::Pointer { tail, wide_niche } => Some(Skeleton::Pointer {
                        tail,
                        wide_niche: wide_niche || (pat == ty::NOT_NULL && layouts.source),
                    }),
                    Skeleton::Known(lay) => {
                        let niche = if pat == ty::NOT_NULL {
                            let tag = if lay.size == word { base } else { ty::USIZE };
                            make_niche(word as u8, NicheKind::NonZero, tag, layouts.compact)
                        } else {
                            let width = lay.size as u8;
                            let kind = range_niche(self.out.types.pattern_ranges(pat), width)?;
                            make_niche(width, kind, base, layouts.compact)
                        };
                        Some(Skeleton::Known(KnownLay { niche, ..lay }))
                    }
                }
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let Skeleton::Known(e) = self.skeleton(layouts, env, sized, elem, depth + 1)?
                else {
                    return None;
                };
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                let size = e.size.checked_mul(len)?;
                Some(Skeleton::Known(KnownLay {
                    size,
                    align: e.align,
                    inhabited: len == 0 || e.inhabited,
                    niche: e.niche.filter(|_| layouts.compact && len != 0),
                }))
            }
            TyKind::Tuple(list) => {
                let items: Vec<TyId> = self.out.types.list(list).to_vec();
                let mut fields = Vec::with_capacity(items.len());
                for item in items {
                    let Skeleton::Known(lay) =
                        self.skeleton(layouts, env, sized, item, depth + 1)?
                    else {
                        return None;
                    };
                    fields.push(lay);
                }
                Some(Skeleton::Known(layout_struct_fields(
                    layouts.compact.then_some(Order::Tailed),
                    layouts.compact,
                    &fields,
                    Stated::default(),
                    false,
                    false,
                )))
            }
            TyKind::Adt { def, targs, .. } => {
                self.adt_skeleton(layouts, env, sized, (def, targs), depth)
            }
            TyKind::Slice(_)
            | TyKind::Dynamic { .. }
            | TyKind::Foreign { .. }
            | TyKind::Param { .. }
            | TyKind::Projection { .. }
            | TyKind::Opaque { .. }
            | TyKind::ArrayN { .. }
            | TyKind::Closure { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => None,
        }
    }

    fn pointer_skeleton(
        &mut self,
        layouts: &Layouts,
        env: &[TraitRef],
        sized: &[u32],
        pointee: TyId,
        is_ref: bool,
        ptr_ty: TyId,
    ) -> Option<Skeleton> {
        let word = self.platform().word();
        Some(match self.pointer_tail(env, sized, pointee) {
            PointerTail::Thin => Skeleton::Known(KnownLay {
                size: word,
                align: word,
                inhabited: true,
                niche: is_ref
                    .then(|| make_niche(word as u8, NicheKind::NonZero, ptr_ty, layouts.compact))
                    .flatten(),
            }),
            PointerTail::Wide => Skeleton::Known(KnownLay {
                size: 2 * word,
                align: word,
                inhabited: true,
                niche: (is_ref && layouts.compact)
                    .then(|| make_niche(word as u8, NicheKind::NonZero, ty::USIZE, true))
                    .flatten(),
            }),
            PointerTail::Open(tail) => Skeleton::Pointer {
                tail,
                wide_niche: is_ref && layouts.compact,
            },
        })
    }

    fn pointer_tail(&mut self, env: &[TraitRef], sized: &[u32], pointee: TyId) -> PointerTail {
        let mut t = pointee;
        for _ in 0..TAIL_DEPTH {
            t = self.norm_erased(env, t);
            let types = &self.out.types;
            let records = &self.out.records;
            match types.kind(t) {
                TyKind::Prim(_) if t == ty::STR => return PointerTail::Wide,
                TyKind::Slice(_) | TyKind::Dynamic { .. } => return PointerTail::Wide,
                TyKind::Tuple(list) => match types.list(list).last() {
                    Some(&last) => t = last,
                    None => return PointerTail::Thin,
                },
                TyKind::Pattern { base, .. } => t = base,
                TyKind::Param { def, .. } => {
                    return if sized_param(types, records, def) || sized.contains(&def) {
                        PointerTail::Thin
                    } else {
                        PointerTail::Open(t)
                    };
                }
                TyKind::Projection { def, .. } => {
                    return if !relaxed_assoc(records, def) || records.sized_assumed(types, t) {
                        PointerTail::Thin
                    } else {
                        PointerTail::Open(t)
                    };
                }
                TyKind::Opaque { .. } => {
                    return if types.is_sized(t) {
                        PointerTail::Thin
                    } else {
                        PointerTail::Open(t)
                    };
                }
                TyKind::Adt { def, targs, .. } => {
                    let Some(&adt) = records.of_def.get(&def) else {
                        return PointerTail::Thin;
                    };
                    let a = records.adts[adt as usize];
                    if a.is_enum || a.is_union || a.count == 0 {
                        return PointerTail::Thin;
                    }
                    let Some(last) = records.variant_fields(a.first).last().map(|f| f.ty) else {
                        return PointerTail::Thin;
                    };
                    let args: Vec<TyId> = types.list(targs).to_vec();
                    t = if !args.is_empty() && self.out.types.has_params(last) {
                        self.out.types.subst(
                            last,
                            Subst {
                                regions: None,
                                types: &args,
                            },
                        )
                    } else {
                        last
                    };
                }
                _ => return PointerTail::Thin,
            }
        }
        PointerTail::Thin
    }

    fn adt_skeleton(
        &mut self,
        layouts: &Layouts,
        env: &[TraitRef],
        sized: &[u32],
        (def, targs): (u32, List),
        depth: u32,
    ) -> Option<Skeleton> {
        let &adt = self.out.records.of_def.get(&def)?;
        let a = self.out.records.adts[adt as usize];
        let args: Vec<TyId> = self.out.types.list(targs).to_vec();
        let min_align = u64::from(a.repr.align).max(1);
        if a.is_union {
            let fields = self.variant_skeletons(layouts, env, sized, a.first, &args, depth)?;
            let mut size = 0u64;
            let mut align = min_align;
            for f in fields {
                let Skeleton::Known(lay) = f else {
                    return None;
                };
                size = size.max(lay.size);
                let falign = match a.repr.packed {
                    0 => lay.align.max(1),
                    p => lay.align.max(1).min(u64::from(p)),
                };
                align = align.max(falign);
            }
            return Some(Skeleton::Known(KnownLay::plain(
                round_up(size, align),
                align,
                true,
            )));
        }
        if a.repr.simd {
            let fields = self.variant_skeletons(layouts, env, sized, a.first, &args, depth)?;
            let [Skeleton::Known(field)] = fields[..] else {
                return None;
            };
            let raw = self.out.records.variant_fields(a.first)[0].ty;
            let fty = self.subst_field(raw, &args);
            let fty = self.norm_erased(env, fty);
            let lanes = match self.out.types.kind(fty) {
                TyKind::Array { len_lo, len_hi, .. } => u64::from(len_lo) | u64::from(len_hi) << 32,
                _ => 0,
            };
            let v_size = field.size.max(1);
            let v_align = match a.repr.packed != 0 && !lanes.is_power_of_two() {
                true => v_size.isolate_lowest_one(),
                false => v_size.next_power_of_two(),
            };
            let align = v_align.max(min_align);
            return Some(Skeleton::Known(KnownLay::plain(
                round_up(field.size, align),
                align,
                field.inhabited,
            )));
        }
        if !a.is_enum {
            let fields = self.variant_skeletons(layouts, env, sized, a.first, &args, depth)?;
            let hide = def == self.out.records.unsafe_cell;
            if let Some(known) = all_known(&fields) {
                let records = &self.out.records;
                let index = |def: u32| records.of_def.get(&def).copied();
                let order = (layouts.compact && a.repr.is_ordered()).then(|| {
                    let types = &self.out.types;
                    match compactlayout::may_be_unsized(types, records, &index, def) {
                        Some(false) => Order::Struct,
                        _ => Order::Tailed,
                    }
                });
                let lay = layout_struct_fields(
                    order,
                    layouts.compact,
                    &known,
                    a.repr.stated(),
                    a.repr.transparent,
                    hide,
                );
                return Some(Skeleton::Known(lay));
            }
            if a.repr.packed == 0 && a.repr.align == 0 {
                return single_pointer(&fields, hide);
            }
            return None;
        }
        self.enum_skeleton(layouts, env, sized, (def, adt), &args, depth)
    }

    fn enum_skeleton(
        &mut self,
        layouts: &Layouts,
        env: &[TraitRef],
        sized: &[u32],
        (def, adt): (u32, u32),
        args: &[TyId],
        depth: u32,
    ) -> Option<Skeleton> {
        let a = self.out.records.adts[adt as usize];
        let min_align = u64::from(a.repr.align).max(1);
        if a.count == 0 {
            return Some(Skeleton::Known(KnownLay::plain(0, min_align, false)));
        }
        let mut variants = Vec::with_capacity(a.count as usize);
        for v in a.first..a.first + a.count {
            variants.push(self.variant_skeletons(layouts, env, sized, v, args, depth)?);
        }
        if let Some(known_variants) = variants
            .iter()
            .map(|v| all_known(v))
            .collect::<Option<Vec<Vec<KnownLay>>>>()
        {
            return Some(Skeleton::Known(self.known_enum_layout(
                layouts,
                (def, adt),
                &known_variants,
            )?));
        }
        if a.repr.packed != 0 || a.repr.align != 0 {
            return None;
        }
        if a.count == 1 && (a.repr.is_default() || a.repr.transparent) {
            return single_pointer(&variants[0], false);
        }
        if a.count == 2 && a.repr.is_default() {
            let is_unit = |v: &[Skeleton]| {
                v.iter()
                    .all(|f| matches!(f, Skeleton::Known(l) if l.is_unit_zst()))
            };
            let payload_ptr = |v: &[Skeleton]| match single_pointer(v, false) {
                Some(Skeleton::Pointer {
                    tail,
                    wide_niche: true,
                }) => Some(Skeleton::Pointer {
                    tail,
                    wide_niche: false,
                }),
                _ => None,
            };
            if is_unit(&variants[0]) {
                return payload_ptr(&variants[1]);
            }
            if is_unit(&variants[1]) {
                return payload_ptr(&variants[0]);
            }
        }
        None
    }

    fn known_enum_layout(
        &self,
        layouts: &Layouts,
        (def, adt): (u32, u32),
        variants: &[Vec<KnownLay>],
    ) -> Option<KnownLay> {
        let a = self.out.records.adts[adt as usize];
        let min_align = u64::from(a.repr.align).max(1);
        let exists = |v: u32| variants[(v - a.first) as usize].iter().all(|f| f.inhabited);
        if layouts.compact && a.repr.is_default() {
            if a.count == 1 {
                return Some(layout_struct_fields(
                    Some(Order::Struct),
                    true,
                    &variants[0],
                    a.repr.stated(),
                    false,
                    false,
                ));
            }
            let parts: Vec<Vec<Part>> = variants
                .iter()
                .map(|v| v.iter().map(|f| f.as_part()).collect())
                .collect();
            let range = self
                .out
                .records
                .discr_range(adt, self.platform(), exists)
                .unwrap_or_else(|| compactlayout::Range::declared(a.count));
            let e = compactlayout::enumerate(&parts, range, min_align, self.platform());
            let inhabited = variants.iter().any(|v| v.iter().all(|f| f.inhabited));
            return Some(KnownLay {
                size: e.size,
                align: e.align.max(1),
                inhabited,
                niche: e.niche,
            });
        }
        if layouts.source
            && !layouts.compact
            && a.repr.is_default()
            && a.count == 2
            && let Some(lay) = source_pair_known(variants)
        {
            return Some(lay);
        }
        if !layouts.source && def == self.k.library.option_enum && a.count == 2 {
            let fields = self.out.records.variant_fields(a.first + 1);
            if let [field] = fields
                && let [payload] = variants[1].as_slice()
                && matches!(
                    self.out.types.kind(field.ty),
                    TyKind::Reference { .. } | TyKind::Function { .. }
                )
                && payload.size == self.platform().word()
            {
                return Some(KnownLay::plain(payload.size, payload.align, true));
            }
        }
        let tag = enum_tag(&self.out.records, adt);
        let tag_size = tag.map_or(0, |int| prim_size(ty::int_ty(int), self.platform()));
        let start = if a.repr.c {
            let max_align = variants
                .iter()
                .flat_map(|v| v.iter().map(|f| f.align))
                .fold(1u64, u64::max);
            round_up(tag_size, max_align)
        } else {
            tag_size
        };
        let mut size = 0u64;
        let mut align = min_align.max(tag_size);
        let mut inhabited = false;
        for v in variants {
            let mut end = start;
            let mut v_align = 1u64;
            let mut v_inhab = true;
            for f in v {
                let offset = if a.repr.transparent {
                    0
                } else {
                    round_up(end, f.align)
                };
                end = end.max(offset.saturating_add(f.size));
                v_align = v_align.max(f.align);
                v_inhab &= f.inhabited;
            }
            size = size.max(end);
            align = align.max(v_align);
            inhabited |= v_inhab;
        }
        let niche = (layouts.compact)
            .then(|| {
                let int = tag?;
                let range = (self.out.records).discr_range(adt, self.platform(), exists)?;
                compactlayout::tag_niche(int, range, self.platform())
            })
            .flatten();
        Some(KnownLay {
            size: round_up(size, align),
            align,
            inhabited,
            niche,
        })
    }

    fn variant_skeletons(
        &mut self,
        layouts: &Layouts,
        env: &[TraitRef],
        sized: &[u32],
        variant: u32,
        args: &[TyId],
        depth: u32,
    ) -> Option<Vec<Skeleton>> {
        let raw_fields: Vec<TyId> = self
            .out
            .records
            .variant_fields(variant)
            .iter()
            .map(|f| f.ty)
            .collect();
        let mut out = Vec::with_capacity(raw_fields.len());
        for raw in raw_fields {
            let fty = self.subst_field(raw, args);
            out.push(self.skeleton(layouts, env, sized, fty, depth + 1)?);
        }
        Some(out)
    }

    fn subst_field(&mut self, field: TyId, args: &[TyId]) -> TyId {
        if !args.is_empty() && self.out.types.has_params(field) {
            self.out.types.subst(
                field,
                Subst {
                    regions: None,
                    types: args,
                },
            )
        } else {
            field
        }
    }
}

fn all_known(fields: &[Skeleton]) -> Option<Vec<KnownLay>> {
    let mut out = Vec::with_capacity(fields.len());
    for &f in fields {
        let Skeleton::Known(lay) = f else {
            return None;
        };
        out.push(lay);
    }
    Some(out)
}

/// The layout of a struct of `fields`: in the compact model's `order`, or as
/// declared.
fn layout_struct_fields(
    order: Option<Order>,
    compact_niche: bool,
    fields: &[KnownLay],
    stated: Stated,
    transparent: bool,
    hide_niche: bool,
) -> KnownLay {
    let inhabited = fields.iter().all(|f| f.inhabited);
    if let Some(order) = order {
        let parts: Vec<Part> = fields.iter().map(|f| f.as_part()).collect();
        let mut offsets = Vec::with_capacity(parts.len());
        let run = compactlayout::place(&parts, order, stated, &mut offsets);
        return KnownLay {
            size: run.size,
            align: run.align,
            inhabited,
            niche: run.niche.filter(|_| !hide_niche),
        };
    }
    let mut end = 0u64;
    let mut align = 1u64;
    let mut niche = None;
    for f in fields {
        let f_align = match stated.packed {
            0 => f.align.max(1),
            p => f.align.max(1).min(p),
        };
        let offset = if transparent {
            0
        } else {
            round_up(end, f_align)
        };
        end = end.max(offset.saturating_add(f.size));
        align = align.max(f_align);
        if transparent && (f.size != 0 || f.align > 1) {
            niche = f.niche;
        } else if compact_niche {
            let shifted = f.niche.and_then(|n| n.at(offset));
            niche = compactlayout::larger(niche, shifted);
        }
    }
    let align = align.max(stated.align);
    KnownLay {
        size: round_up(end, align),
        align,
        inhabited,
        niche: niche.filter(|_| !hide_niche),
    }
}

fn source_pair_known(variants: &[Vec<KnownLay>]) -> Option<KnownLay> {
    let zero_sized = |v: &[KnownLay]| v.first().is_some_and(|f| f.size == 0);
    let (payload, held) = match (variants[0].len(), variants[1].len()) {
        (0, 1) => (&variants[1][0], false),
        (1, 0) => (&variants[0][0], false),
        (1, 1) if zero_sized(&variants[0]) => (&variants[1][0], true),
        (1, 1) if zero_sized(&variants[1]) => (&variants[0][0], true),
        _ => return None,
    };
    let niche = payload.niche.and_then(|n| Some((n, n.value()?)));
    if niche.is_none() && held {
        return None;
    }
    let inhabited = variants.iter().any(|v| v.iter().all(|f| f.inhabited));
    if let Some((n, _)) = niche {
        return Some(KnownLay {
            size: payload.size,
            align: payload.align.max(1),
            inhabited,
            niche: Some(Niche {
                used: n.used + 1,
                ..n
            }),
        });
    }
    let align = payload.align.max(1);
    let size = round_up(round_up(1, align).saturating_add(payload.size), align);
    Some(KnownLay::plain(size, align, inhabited))
}
