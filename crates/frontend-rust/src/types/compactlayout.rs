//! The compact layout of default-representation types in a whole graph.
//!
//! A build of a source core and its guests as one unit lays out its own
//! types, so it may place fields and variants as it likes; this model
//! places them as rustc's does, to its sizes. The runtime layouts
//! ([`super::layout`]) and the typer's constant layouts
//! ([`super::constlayout`]) both ask it, so that `size_of` in a constant
//! is the size a value has.
//!
//! - A struct's or tuple's fields are placed by descending alignment, an
//!   array of bytes with the words it is as large as, and among equals the
//!   one with the most niche values first; a tuple and a struct whose last
//!   field may be unsized keep that field last, after the others in an
//!   order that does not depend on it, so that the struct unsizes in place.
//!   Where the niche is then at neither end, the fields are placed again
//!   with the niches last, if that leaves more room before it than there
//!   was on either side: other variants of an enum need room beside it.
//! - An enum of several variants has either a tag, the smallest integer
//!   that holds its discriminants, before the fields of each variant by
//!   ascending alignment (widened to the bytes before the first field: a
//!   whole word is written and read); or no tag of its own, when the
//!   largest variant has a field with enough invalid values and every
//!   other variant fits before or after that field: each other variant is
//!   then one of those values. The smaller is chosen, on a tie the one
//!   that leaves more invalid values, then the tag.
//! - A variant that no value has and whose fields have no size takes no
//!   part: `Result<Infallible, E>`, which `?` passes an error in, is
//!   placed as `E`. When it leaves one variant, that one is laid out as
//!   a struct and nothing tells it apart.
//! - A type's niche is its fields' (or its tag's) with the most invalid
//!   values left: a `bool`'s, a `char`'s, a reference's or function
//!   pointer's null, a range pattern's, a tag's. An `UnsafeCell` hides
//!   its contents' (a shared reference may write there), and a union has
//!   none.
//! - A packed struct is placed by the same rules, with no alignment above
//!   the stated one.
//!
//! Two things differ from rustc. A tag has eight bytes at most, also before
//! fields aligned to sixteen, so an enum around such an enum may be smaller.
//! And an enum with a stated alignment and no value keeps the alignment.
//!
//! An explicit representation (`C`, an integer, `transparent`, `simd`)
//! keeps the layout it states, and any other unit the course's.

use std::cmp::Reverse;

use super::adt::Adts;
use super::layout::Niche;
use super::niche::{NicheKind, width_mask};
use super::ty::{self, TyId, TyKind, Types};
use crate::configuration::Platform;
use crate::literal::IntTy;
use crate::names::Crate;

/// The invalid values of a `char`'s four bytes.
pub const CHAR: NicheKind = NicheKind::Below(char::MAX as u128);

/// The deepest path of last fields walked.
const TAIL_DEPTH: u32 = 64;

/// Whether crate `k` is compiled for the hosted toolchain
/// ([`Crate::hosted`]).
pub fn applies(k: &Crate) -> bool {
    k.source_layout && k.hosted
}

/// The largest object that crosses a call as a scalar: two words, as a wide
/// pointer has. More are no register's anywhere, and shifting them out of
/// an integer costs more than the memory.
pub fn largest_scalar(on: Platform) -> u64 {
    2 * on.word()
}

/// The bytes kept for a value of `size` bytes outside an aggregate: a
/// whole scalar's when it crosses calls as one ([`crate::lower`]'s
/// `compact`), so that it is read and written at once.
pub fn held_size(size: u64, on: Platform) -> u64 {
    match size {
        3.. if size < largest_scalar(on) => size.next_power_of_two(),
        _ => size,
    }
}

/// A field's storage.
#[derive(Clone, Copy, Debug, Default)]
pub struct Part {
    pub size: u64,
    pub align: u64,
    pub niche: Option<Niche>,
    /// Whether it is of a type without size that has no value.
    pub never: bool,
}

impl Part {
    /// How many values the field's niche has left.
    fn free(&self) -> u128 {
        self.niche.map_or(0, |n| n.kind.available(n.used))
    }
}

/// The one of two niches with more values left, `a` on a tie.
pub fn larger(a: Option<Niche>, b: Option<Niche>) -> Option<Niche> {
    let left = |n: &Option<Niche>| n.map_or(0, |n| n.kind.available(n.used));
    if left(&b) > left(&a) { b } else { a }
}

/// Discriminant bits `bits` of type `int` as a value.
pub fn discriminant(bits: u128, int: IntTy, on: Platform) -> Option<i128> {
    let width = int.bits(on);
    if width >= 128 {
        let value = bits as i128;
        return (int.is_signed() || value >= 0).then_some(value);
    }
    let shift = 128 - width;
    Some(match int.is_signed() {
        true => ((bits << shift) as i128) >> shift,
        false => ((bits << shift) >> shift) as i128,
    })
}

/// What an enum's discriminants say about the values of its tag.
#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub least: i128,
    pub most: i128,
    /// The two neighbors furthest apart, where a tag can have more room
    /// than beyond both ends.
    gap: Option<(i128, i128)>,
}

impl Range {
    /// That of `count` variants in declaration order.
    pub fn declared(count: u32) -> Range {
        Range {
            least: 0,
            most: i128::from(count.saturating_sub(1)),
            gap: None,
        }
    }

    /// That of these discriminants, of one variant's for an enum without
    /// any; `None` if one is.
    pub fn of(values: impl Iterator<Item = Option<i128>> + Clone) -> Option<Range> {
        let mut ends = None;
        for value in values.clone() {
            let value = value?;
            let (least, most) = ends.unwrap_or((value, value));
            ends = Some((value.min(least), value.max(most)));
        }
        let Some((least, most)) = ends else {
            return Some(Range::declared(1));
        };
        // At most half the values of a byte leave as many beyond the ends.
        let gap = (most.wrapping_sub(least) as u128 > 1 << 7).then(|| {
            let mut sorted: Vec<i128> = values.flatten().collect();
            sorted.sort_unstable();
            let neighbors = sorted.windows(2).map(|pair| (pair[0], pair[1]));
            neighbors.max_by_key(|&(below, above)| above.wrapping_sub(below) as u128)
        });
        Some(Range {
            least,
            most,
            gap: gap.flatten(),
        })
    }

    /// The bits of the first and the last valid value of a `width`-byte
    /// tag: from one to the other, past the greatest to zero when that is
    /// shorter, lie all discriminants (rustc's
    /// `WrappingRange::smallest_range_containing`).
    fn valid(&self, width: u8) -> (u128, u128) {
        let mask = width_mask(width);
        let past = |below: i128, above: i128| above.wrapping_sub(below).wrapping_sub(1) as u128;
        let beyond = past(self.most, self.least) & mask;
        let (first, last) = match self.gap {
            Some((below, above)) if past(below, above) > beyond => (above, below),
            _ => (self.least, self.most),
        };
        (first as u128 & mask, last as u128 & mask)
    }

    /// Whether `bits` are a valid value of a `width`-byte tag.
    pub fn holds(&self, width: u8, bits: u128) -> bool {
        let (first, last) = self.valid(width);
        let mask = width_mask(width);
        bits.wrapping_sub(first) & mask <= last.wrapping_sub(first) & mask
    }

    /// The number that every valid value of a `width`-byte tag is less than,
    /// where the valid ones do not go on from the greatest value to zero.
    pub fn limit(&self, width: u8) -> Option<u128> {
        let (first, last) = self.valid(width);
        (first <= last && last < width_mask(width)).then(|| last + 1)
    }
}

/// How the end of a type's storage may lack a size.
enum End {
    Sized,
    Unsized,
    /// As the type argument at this position does.
    Argument(u32),
}

/// Whether some instance of struct definition `def` has an unsized last
/// field: every one keeps that field last. `index` gives a definition's
/// record; `None` when one is not known yet.
pub fn may_be_unsized(
    types: &Types,
    adts: &Adts,
    index: &dyn Fn(u32) -> Option<u32>,
    def: u32,
) -> Option<bool> {
    Some(!matches!(end_of(types, adts, index, def, 0)?, End::Sized))
}

/// How definition `def`'s last field may lack a size.
fn end_of(
    types: &Types,
    adts: &Adts,
    index: &dyn Fn(u32) -> Option<u32>,
    def: u32,
    depth: u32,
) -> Option<End> {
    let a = &adts.adts[index(def)? as usize];
    if a.is_enum || a.is_union {
        return Some(End::Sized);
    }
    let Some(last) = adts.variant_fields(a.first).last() else {
        return Some(End::Sized);
    };
    end_of_type(types, adts, index, last.ty, depth + 1)
}

fn end_of_type(
    types: &Types,
    adts: &Adts,
    index: &dyn Fn(u32) -> Option<u32>,
    ty: TyId,
    depth: u32,
) -> Option<End> {
    if depth > TAIL_DEPTH {
        return Some(End::Unsized);
    }
    Some(match types.kind(ty) {
        TyKind::Param { def, index } if types.is_unsized_param(def) => End::Argument(index),
        TyKind::Prim(_) if ty == ty::STR => End::Unsized,
        TyKind::Slice(_)
        | TyKind::Dynamic { .. }
        | TyKind::Foreign { .. }
        | TyKind::Projection { .. }
        | TyKind::Opaque { .. } => End::Unsized,
        TyKind::Tuple(items) => match types.list(items).last() {
            Some(&last) => end_of_type(types, adts, index, last, depth + 1)?,
            None => End::Sized,
        },
        TyKind::Adt { def, targs, .. } => match end_of(types, adts, index, def, depth + 1)? {
            End::Argument(at) => match types.list(targs).get(at as usize) {
                Some(&arg) => end_of_type(types, adts, index, arg, depth + 1)?,
                None => End::Unsized,
            },
            end => end,
        },
        _ => End::Sized,
    })
}

/// The order of tuple or closure type `ty`'s parts. A tuple's last stays
/// last, sized or not.
pub fn product_order(types: &Types, ty: TyId) -> Order {
    match types.kind(ty) {
        TyKind::Tuple(_) => Order::Tailed,
        _ => Order::Struct,
    }
}

/// What a run of placed fields comes to: its size is padded to its alignment.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub size: u64,
    pub align: u64,
    pub niche: Option<Niche>,
}

impl Run {
    /// The bytes before and after its niche.
    fn beside_niche(&self) -> Option<(u64, u64)> {
        let niche = self.niche?;
        let before = u64::from(niche.offset);
        let end = before + u64::from(niche.width);
        Some((before, self.size.saturating_sub(end)))
    }
}

/// The order a run's fields are placed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// By descending alignment: a struct's.
    Struct,
    /// By descending alignment, the last field last: a tuple's, and a
    /// struct's whose last field may be unsized.
    Tailed,
    /// By ascending alignment: a variant's after its tag of so many bytes.
    Tagged(u64),
}

/// The alignments that a representation states.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stated {
    /// The greatest of a field, or zero.
    pub packed: u64,
    /// The least of the type, or zero.
    pub align: u64,
}

impl Stated {
    /// Only a least alignment.
    pub fn least(align: u64) -> Stated {
        Stated { packed: 0, align }
    }

    fn field(&self, part: &Part) -> u64 {
        match self.packed {
            0 => part.align.max(1),
            packed => part.align.max(1).min(packed),
        }
    }
}

pub fn round_up(value: u64, align: u64) -> u64 {
    let align = align.max(1);
    value.saturating_add(align - 1) / align * align
}

/// Places `parts`, pushing their offsets in declaration order.
pub fn place(parts: &[Part], order: Order, stated: Stated, offsets: &mut Vec<u64>) -> Run {
    let first = offsets.len();
    if parts.len() <= 1 {
        let mut run = Placed::new(order, stated);
        offsets.extend(parts.iter().map(|part| run.add(part, false)));
        return run.finish();
    }
    let run = place_toward(parts, (order, false), stated, offsets);
    if order != Order::Tailed
        && let Some((before, after)) = run.beside_niche()
        && before != 0
        && after != 0
    {
        let end = offsets.len();
        let other = place_toward(parts, (order, true), stated, offsets);
        if (other.beside_niche()).is_some_and(|(room, _)| room > before && room > after) {
            offsets.drain(first..end);
            return other;
        }
        offsets.truncate(end);
    }
    run
}

/// Places `parts` with the greatest niches of an alignment first, or last
/// if `late`.
fn place_toward(
    parts: &[Part],
    (order, late): (Order, bool),
    stated: Stated,
    offsets: &mut Vec<u64>,
) -> Run {
    let first = offsets.len();
    offsets.resize(first + parts.len(), 0);
    let sorted = match order {
        Order::Tailed => parts.len().saturating_sub(1),
        _ => parts.len(),
    };
    // Each field's sort key, least first, and its index.
    let mut by: Vec<(u32, u128, u64, u32)> =
        (0..parts.len() as u32).map(|i| (0, 0, 0, i)).collect();
    if sorted > 1 {
        let movable = &parts[..sorted];
        let widest = movable.iter().map(|p| p.align.max(1)).max().unwrap_or(1);
        let most = movable.iter().map(Part::free).max().unwrap_or(0);
        for (part, key) in movable.iter().zip(&mut by) {
            let free = part.free();
            // The logarithm of the alignment that its size allows as well.
            let align = stated.field(part);
            let by_size = align.max(part.size).trailing_zeros();
            let class = match late {
                _ if stated.packed != 0 => align.trailing_zeros(),
                _ if most == 0 => by_size,
                false => by_size.min(widest.trailing_zeros()),
                true if free == most => align.trailing_zeros(),
                true => by_size,
            };
            let (before, width) = part.niche.map_or((0, 0), |n| (n.offset, n.width));
            let before = u64::from(before);
            let after = part.size.saturating_sub(before + u64::from(width));
            (key.0, key.1, key.2) = match order {
                Order::Tagged(_) => (class, free, 0),
                _ if late => (!class, free, !after),
                _ => (!class, !free, before),
            };
        }
        by[..sorted].sort_unstable();
    }
    let mut run = Placed::new(order, stated);
    for (_, _, _, i) in by {
        offsets[first + i as usize] = run.add(&parts[i as usize], late);
    }
    run.finish()
}

/// The fields placed so far.
struct Placed {
    stated: Stated,
    end: u64,
    align: u64,
    niche: Option<Niche>,
    /// How many values its niche has left.
    free: u128,
}

impl Placed {
    fn new(order: Order, stated: Stated) -> Placed {
        let end = match order {
            Order::Tagged(tag) => tag,
            _ => 0,
        };
        Placed {
            stated,
            end,
            align: end.max(stated.align).max(1),
            niche: None,
            free: 0,
        }
    }

    /// Places `part` next, at the offset it gives. Of equal niches the first
    /// is kept, or the last if `late`.
    fn add(&mut self, part: &Part, late: bool) -> u64 {
        let align = self.stated.field(part);
        let offset = round_up(self.end, align);
        self.end = offset.saturating_add(part.size);
        self.align = self.align.max(align);
        if let Some(niche) = part.niche {
            let free = part.free();
            if (free > self.free || late && free == self.free && free != 0)
                && let Some(niche) = niche.at(offset)
            {
                self.free = free;
                self.niche = Some(niche);
            }
        }
        offset
    }

    fn finish(self) -> Run {
        Run {
            size: round_up(self.end, self.align),
            align: self.align,
            niche: self.niche,
        }
    }
}

/// How an enum's variants are told apart.
#[derive(Clone, Copy, Debug)]
pub enum Tag {
    /// They are not: a value is always the one at this index.
    Sole(u32),
    /// Its discriminant, at offset zero.
    Discriminant(IntTy),
    /// A niche of its `carrier`'s payload.
    Niche(Niche, Carrier),
}

/// An enum whose variants but `payload` (by index) are consecutive
/// values, from `start`, of a niche of that variant's payload. Those before
/// the `first` other that can exist and after the last have no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Carrier {
    pub payload: u32,
    pub first: u32,
    pub start: u128,
    /// How many of the others have a value.
    pub others: u32,
    /// The greatest value, which zero follows.
    pub last: u128,
}

impl Carrier {
    /// The variant at index `payload` as an enum's only one with a value.
    pub fn sole(payload: u32) -> Carrier {
        Carrier {
            payload,
            first: 0,
            start: 0,
            others: 0,
            last: 0,
        }
    }

    /// Whether the payload's variant is the only one with a value.
    pub fn is_sole(&self) -> bool {
        self.others == 0
    }

    /// The value of the variant at index `v`; `None` for the payload's
    /// and one that has none.
    pub fn value(&self, v: u32) -> Option<u128> {
        let after = self.is_between() && v > self.payload;
        let at = v.checked_sub(self.first)?.checked_sub(u32::from(after))?;
        (v != self.payload && at < self.others)
            .then(|| self.start.wrapping_add(u128::from(at)) & self.last)
    }

    /// Whether the payload's variant is between the others.
    pub fn is_between(&self) -> bool {
        self.payload > self.first && self.payload < self.first + self.others
    }

    /// The index of the variant whose value `bits` are, the payload's
    /// when they are none's.
    pub fn variant(&self, bits: u128) -> u32 {
        match bits.wrapping_sub(self.start) & self.last {
            at if at < u128::from(self.others) => {
                let v = self.first + at as u32;
                v + u32::from(self.is_between() && v >= self.payload)
            }
            _ => self.payload,
        }
    }
}

/// An enum's layout; its fields' offsets are in declaration order over
/// all variants.
#[derive(Clone, Debug)]
pub struct Enum {
    pub size: u64,
    pub align: u64,
    pub offsets: Vec<u64>,
    pub tag: Tag,
    pub niche: Option<Niche>,
}

/// The layout of a default-representation enum of at least two variants,
/// each its fields, whose discriminants lie in `range`.
pub fn enumerate(variants: &[Vec<Part>], range: Range, min_align: u64, on: Platform) -> Enum {
    let mut present = (0..variants.len()).filter(|&v| !absent(&variants[v]));
    match (present.next(), present.next()) {
        (Some(v), None) => return sole(variants, v, min_align),
        (None, _) => return sole(variants, 0, min_align),
        _ => {}
    }
    let tagged = tagged(variants, range, min_align, on);
    match carried(variants, min_align) {
        Some(carried) => {
            let left = |e: &Enum| e.niche.map_or(0, |n| n.kind.available(n.used));
            let key = |e: &Enum| (e.size, Reverse(left(e)));
            match key(&carried) < key(&tagged) {
                true => carried,
                false => tagged,
            }
        }
        None => tagged,
    }
}

/// Whether a variant of these fields takes no part in its enum's layout.
fn absent(parts: &[Part]) -> bool {
    parts.iter().any(|p| p.never) && parts.iter().all(|p| p.size == 0 && p.align <= 1)
}

/// The layout of the variant at index `v`, the others being absent.
fn sole(variants: &[Vec<Part>], v: usize, min_align: u64) -> Enum {
    let before = variants[..v].iter().map(Vec::len).sum();
    let after = variants[v + 1..].iter().map(Vec::len).sum::<usize>();
    let mut offsets = vec![0; before];
    let stated = Stated::least(min_align);
    let run = place(&variants[v], Order::Struct, stated, &mut offsets);
    offsets.resize(offsets.len() + after, 0);
    Enum {
        size: run.size,
        align: run.align,
        offsets,
        tag: Tag::Sole(v as u32),
        niche: run.niche,
    }
}

/// The smallest integer of at least `bytes` bytes that holds `range`.
fn tag_of(range: Range, bytes: u64, on: Platform) -> IntTy {
    let (lo, hi) = (range.least, range.most);
    let unsigned = [IntTy::U8, IntTy::U16, IntTy::U32, IntTy::U64];
    let signed = [IntTy::I8, IntTy::I16, IntTy::I32, IntTy::I64];
    let holds = |int: &&IntTy| {
        let bits = int.bits(on);
        u64::from(bits / 8) >= bytes
            && match lo < 0 {
                true => lo >= -(1i128 << (bits - 1)) && hi < 1i128 << (bits - 1),
                false => hi < 1i128 << bits,
            }
    };
    let among = if lo < 0 { &signed } else { &unsigned };
    let widest = among[3];
    among.iter().find(holds).copied().unwrap_or(widest)
}

/// The invalid values of tag `int`, whose discriminants lie in `range`.
pub fn tag_niche(int: IntTy, range: Range, on: Platform) -> Option<Niche> {
    let width = (int.bits(on) / 8) as u8;
    let (first, last) = range.valid(width);
    let start = last.wrapping_add(1) & width_mask(width);
    let count = first.wrapping_sub(start) & width_mask(width);
    (count != 0).then_some(Niche {
        offset: 0,
        width,
        kind: NicheKind::Run { start, count },
        used: 0,
        tag: ty::int_ty(int),
    })
}

/// The layout with a tag first.
fn tagged(variants: &[Vec<Part>], range: Range, min_align: u64, on: Platform) -> Enum {
    let narrow = tag_of(range, 1, on);
    let start = u64::from(narrow.bits(on) / 8);
    let mut offsets = Vec::new();
    let (mut size, mut align) = (start, min_align.max(start));
    // The alignment of the fields that directly follow the tag.
    let mut next = u64::MAX;
    for parts in variants {
        let first = offsets.len();
        let stated = Stated::least(min_align);
        let run = place(parts, Order::Tagged(start), stated, &mut offsets);
        size = size.max(run.size);
        align = align.max(run.align);
        let placed = parts.iter().zip(&offsets[first..]);
        let sized = placed.filter(|(part, _)| part.size != 0 || part.align > 1);
        if let Some((_, align)) = sized.map(|(part, &at)| (at, part.align)).min() {
            next = next.min(align);
        }
    }
    let wide = match next {
        2 | 4 | 8 => next.max(start),
        16 => 8,
        _ => start,
    };
    for offset in &mut offsets {
        *offset = (*offset).max(wide);
    }
    let int = tag_of(range, wide, on);
    Enum {
        size: round_up(size, align),
        align,
        offsets,
        tag: Tag::Discriminant(int),
        niche: tag_niche(int, range, on),
    }
}

/// The layout over the largest variant's niche, when it has one.
fn carried(variants: &[Vec<Part>], min_align: u64) -> Option<Enum> {
    if variants.iter().flatten().all(|part| part.niche.is_none()) {
        return None;
    }
    let mut offsets = Vec::new();
    let mut runs = Vec::with_capacity(variants.len());
    for parts in variants {
        let first = offsets.len();
        let stated = Stated::least(min_align);
        runs.push((first, place(parts, Order::Struct, stated, &mut offsets)));
    }
    let align = runs.iter().fold(min_align, |a, (_, run)| a.max(run.align));
    let payload = (0..runs.len()).max_by_key(|&v| runs[v].1.size)?;
    let niche = runs[payload].1.niche?;
    // The others from the first to the last that can exist. Rustc keeps a
    // value for the payload's place between them.
    let other = |v: &usize| *v != payload && !absent(&variants[*v]);
    let first = (0..variants.len()).find(other)?;
    let last = (0..variants.len()).rfind(other)?;
    let count = u32::try_from(last - first + 1).ok()?;
    let others = count - u32::from(first < payload && payload < last);
    let (start, left) = niche.take(count)?;
    let size = round_up(runs[payload].1.size, align);
    let (lo, hi) = (
        u64::from(niche.offset),
        u64::from(niche.offset) + u64::from(niche.width),
    );
    for (v, &(first, run)) in runs.iter().enumerate() {
        if v == payload || run.size <= lo {
            continue;
        }
        let shift = round_up(hi, run.align);
        if shift.saturating_add(run.size) > size {
            return None;
        }
        for offset in &mut offsets[first..first + variants[v].len()] {
            *offset += shift;
        }
    }
    let carrier = Carrier {
        payload: payload as u32,
        first: first as u32,
        start,
        others,
        last: width_mask(niche.width),
    };
    Some(Enum {
        size,
        align,
        offsets,
        tag: Tag::Niche(niche, carrier),
        niche: Some(left),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enumerate(variants: &[Vec<Part>], (lo, hi): (i128, i128), min_align: u64) -> Enum {
        let range = Range::of([Some(lo), Some(hi)].into_iter()).unwrap();
        super::enumerate(variants, range, min_align, Platform::default())
    }

    fn int(size: u64) -> Part {
        Part {
            size,
            align: size,
            ..Part::default()
        }
    }

    fn with(size: u64, width: u8, start: u128, count: u128) -> Part {
        let kind = NicheKind::Run { start, count };
        let niche = Some(Niche {
            offset: 0,
            width,
            kind,
            used: 0,
            tag: ty::U8,
        });
        Part {
            size,
            align: size,
            niche,
            never: false,
        }
    }

    fn placed(parts: &[Part], order: Order) -> (Vec<u64>, u64, u64) {
        let mut offsets = Vec::new();
        let run = place(parts, order, Stated::default(), &mut offsets);
        (offsets, run.size, run.align)
    }

    #[test]
    fn structs() {
        // (u8, u32, u8): the word first, then the bytes.
        let parts = [int(1), int(4), int(1)];
        assert_eq!(placed(&parts, Order::Struct), (vec![4, 0, 5], 8, 4));
        // A tail that may be unsized stays last.
        let parts = [int(1), int(4), int(8)];
        assert_eq!(placed(&parts, Order::Tailed), (vec![4, 0, 8], 16, 8));
        // After a byte tag the narrow field comes first.
        let parts = [int(4), int(1)];
        assert_eq!(placed(&parts, Order::Tagged(1)), (vec![4, 1], 8, 4));
        assert_eq!(placed(&[], Order::Tailed), (vec![], 0, 1));
        // Of two words the one with the niche is first.
        let parts = [int(8), with(8, 8, 1 << 63, 1 << 63)];
        assert_eq!(placed(&parts, Order::Struct).0, [8, 0]);
        // Four bytes go with the word, after it.
        let bytes = |size| Part {
            size,
            align: 1,
            ..Part::default()
        };
        let parts = [int(4), int(1), bytes(4)];
        assert_eq!(placed(&parts, Order::Struct), (vec![0, 8, 4], 12, 4));
        // The stated alignments: of the fields at most two bytes, and of
        // the type at least eight.
        let mut offsets = Vec::new();
        let stated = Stated {
            packed: 2,
            align: 8,
        };
        let run = place(&[int(1), int(8)], Order::Struct, stated, &mut offsets);
        assert_eq!((run.size, run.align, &offsets[..]), (16, 8, &[8, 0][..]));
    }

    #[test]
    fn room_beside_niches() {
        let flags = |size: u64, at: u64| {
            let flag = with(1, 1, 2, 254);
            let niche = flag.niche.and_then(|n| n.at(at));
            Part {
                size,
                niche,
                ..flag
            }
        };
        // The flag at the start of the shorter field would be at 2, with
        // nine bytes after it, and that at the end of the longer has eleven
        // before it.
        let parts = [flags(8, 7), flags(4, 2)];
        let mut offsets = Vec::new();
        let run = place(&parts, Order::Struct, Stated::default(), &mut offsets);
        assert_eq!((run.beside_niche(), run.size), (Some((11, 0)), 12));
        assert_eq!(offsets, [4, 0]);
        // A tuple's last stays last, and a variant of ten bytes fits.
        let run = place(&parts, Order::Tailed, Stated::default(), &mut offsets);
        assert_eq!(run.beside_niche(), Some((7, 4)));
        let ten = Part {
            size: 10,
            align: 1,
            ..Part::default()
        };
        assert_eq!(enumerate(&[parts.to_vec(), vec![ten]], (0, 1), 1).size, 12);
    }

    #[test]
    fn tags() {
        // Unit variants: a byte, whose other values are a niche.
        let e = enumerate(&[vec![], vec![], vec![]], (0, 2), 1);
        assert_eq!((e.size, e.align), (1, 1));
        let niche = e.niche.unwrap();
        assert_eq!(niche.take(2).unwrap().0, 3);
        assert_eq!(niche.kind.available(0), 253);
        // The tag widens to the word before the payload.
        let e = enumerate(&[vec![], vec![int(4)]], (0, 1), 1);
        assert_eq!((e.size, e.align, &e.offsets[..]), (8, 4, &[4][..]));
        assert!(matches!(e.tag, Tag::Discriminant(IntTy::U32)));
        // Not past a field beside it.
        let e = enumerate(&[vec![int(1), int(4)], vec![int(2)]], (0, 1), 1);
        assert_eq!((e.size, &e.offsets[..]), (8, &[1, 4, 2][..]));
        assert!(matches!(e.tag, Tag::Discriminant(IntTy::U8)));
        // Negative discriminants: `Ordering`, whose niche is 2 to 254.
        let e = enumerate(&[vec![], vec![], vec![]], (-1, 1), 1);
        assert!(matches!(e.tag, Tag::Discriminant(IntTy::I8)));
        let niche = e.niche.unwrap();
        assert_eq!(
            (niche.take(1).unwrap().0, niche.kind.available(0)),
            (2, 253)
        );
        // 300 variants need two bytes.
        let e = enumerate(&vec![vec![]; 300], (0, 299), 1);
        assert!(matches!(e.tag, Tag::Discriminant(IntTy::U16)));
    }

    #[test]
    fn limits_of_tags() {
        let limit = |values: &[i128], width| {
            let range = Range::of(values.iter().map(|&value| Some(value))).unwrap();
            range.limit(width)
        };
        assert_eq!(limit(&[0, 1, 2], 1), Some(3));
        assert_eq!(limit(&[1, 2, 3], 4), Some(4));
        // Negative ones are great ones.
        assert_eq!(limit(&[-3, -2], 1), Some(255));
        assert_eq!(limit(&[-1, 0, 1], 1), None);
        // From 100 up to -100, or over zero from 200 to 50.
        assert_eq!(limit(&[-100, 100], 1), Some(157));
        assert_eq!(limit(&[0, 50, 200, 255], 1), None);
        assert_eq!(limit(&[0, 255], 1), None);
    }

    #[test]
    fn absent_variants() {
        let never = Part {
            never: true,
            align: 1,
            ..Part::default()
        };
        // `Result<Infallible, String>`: the string's, niche and all.
        let string = vec![int(8), with(8, 8, 1 << 63, 1 << 63), int(8)];
        let e = enumerate(&[vec![never], string.clone()], (0, 1), 1);
        assert_eq!((e.size, &e.offsets[..]), (24, &[0, 8, 0, 16][..]));
        assert!(matches!(e.tag, Tag::Sole(1)));
        assert_eq!(e.niche.unwrap().take(1).unwrap().0, 1 << 63);
        // One with a sized field beside the empty one keeps its place.
        let e = enumerate(&[vec![never, int(4)], vec![int(4)]], (0, 1), 1);
        assert_eq!((e.size, &e.offsets[..]), (8, &[4, 4, 4][..]));
        // Two others: told apart as ever.
        let e = enumerate(&[vec![never], vec![int(4)], vec![]], (0, 2), 1);
        assert_eq!(e.size, 8);
        // None left.
        let e = enumerate(&[vec![never], vec![never]], (0, 1), 1);
        assert_eq!((e.size, e.align), (0, 1));
        let carrier = Carrier::sole(1);
        assert_eq!((carrier.value(0), carrier.value(2)), (None, None));
        assert_eq!((carrier.variant(0), carrier.variant(7)), (1, 1));
    }

    #[test]
    fn niches() {
        // A string's capacity carries four variants, one with a word.
        let string = [with(8, 8, 1 << 63, 1 << 63), int(8), int(8)];
        let e = enumerate(&[string.to_vec(), vec![], vec![], vec![int(4)]], (0, 3), 1);
        assert_eq!((e.size, &e.offsets[..]), (24, &[0, 8, 16, 8][..]));
        let Tag::Niche(niche, carrier) = e.tag else {
            panic!("a tag");
        };
        assert_eq!((niche.offset, carrier.payload), (0, 0));
        let values: Vec<_> = (0..4).map(|v| carrier.value(v)).collect();
        assert_eq!(
            values,
            [
                None,
                Some(1 << 63),
                Some((1 << 63) + 1),
                Some((1 << 63) + 2)
            ]
        );
        for v in 1..4 {
            assert_eq!(carrier.variant(carrier.value(v).unwrap()), v);
        }
        assert_eq!(carrier.variant(5), 0);
        assert_eq!(carrier.variant((1 << 63) + 3), 0);
        assert_eq!(e.niche.unwrap().take(1).unwrap().0, (1 << 63) + 3);
        // A payload in the middle: the others skip it.
        let carrier = Carrier {
            payload: 1,
            first: 0,
            start: 2,
            others: 2,
            last: 255,
        };
        assert_eq!((carrier.value(0), carrier.value(2)), (Some(2), Some(3)));
        assert_eq!(
            (carrier.variant(2), carrier.variant(3), carrier.variant(0)),
            (0, 2, 1)
        );
        // Variants that can't exist at both ends and between, none of which
        // needs a value but the last.
        let never = Part {
            never: true,
            align: 1,
            ..Part::default()
        };
        let flag = with(1, 1, 2, 254);
        let none = vec![never];
        let e = enumerate(
            &[
                none.clone(),
                vec![flag],
                none.clone(),
                vec![],
                none.clone(),
                vec![],
                none,
            ],
            (1, 5),
            1,
        );
        let Tag::Niche(_, carrier) = e.tag else {
            panic!("a tag");
        };
        assert_eq!((e.size, carrier.first, carrier.others), (1, 3, 3));
        let values: Vec<_> = (0..7).map(|v| carrier.value(v)).collect();
        let (none, some) = (None, |n| Some(n));
        assert_eq!(values, [none, none, none, some(2), some(3), some(4), none]);
        assert_eq!([1, 2, 4, 5].map(|bits| carrier.variant(bits)), [1, 3, 5, 1]);
        // One invalid value does not carry two variants.
        let pointer = Part {
            niche: Some(Niche {
                offset: 0,
                width: 8,
                kind: NicheKind::NonZero,
                used: 0,
                tag: ty::USIZE,
            }),
            ..int(8)
        };
        let e = enumerate(&[vec![pointer], vec![]], (0, 1), 1);
        assert_eq!(e.size, 8);
        assert!(e.niche.unwrap().take(1).is_none());
        let e = enumerate(&[vec![pointer], vec![], vec![]], (0, 2), 1);
        assert_eq!(e.size, 16);
        // Another variant that fits on neither side of the niche.
        let e = enumerate(&[string.to_vec(), vec![int(8), int(8), int(4)]], (0, 1), 1);
        assert_eq!(e.size, 32);
    }
}
