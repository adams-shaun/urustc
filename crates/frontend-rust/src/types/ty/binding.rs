//! Which parts of a callable type its own binder's lifetimes name.
//!
//! Code generation erases lifetimes, and yet `for<'a> fn(&'a u8) -> &'a u8`
//! and `for<'a> fn(&'a u8) -> &'static u8` stay two types: each may have an
//! impl of its own, and `Any` tells them apart, or a value could leave with
//! a longer lifetime than it came with. So an erased function pointer or
//! object says in its binder word what the lifetimes no longer do. The word
//! names the list of
//!
//! - how many of its lifetimes the binder uses, then
//! - for each part that names one, the path to that part (its length, then
//!   which part of the part before) and the lifetime's number, in the order
//!   the parts are met.
//!
//! The path leads through the type as it is written, so that what a type
//! parameter stands for moves nothing.

use crate::metadata::Binder;

use super::{List, Region, TyId, TyKind, Types};

/// The bit of a binder word that names a list. Another word is the number
/// of lifetimes its binder declares, named by the type's regions.
const LISTED: u32 = 1 << 31;

/// The binder word of a callable type. How many lifetimes it stands for is
/// for [`Types::binder_count`] to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Binders(u32);

impl Binders {
    pub const NONE: Binders = Binders(0);

    /// The word of a binder that declares `count` lifetimes.
    pub fn declared(count: u32) -> Binders {
        debug_assert!(count & LISTED == 0);
        Binders(count)
    }

    pub fn is_none(self) -> bool {
        self == Binders::NONE
    }

    fn is_listed(self) -> bool {
        self.0 & LISTED != 0
    }

    /// The word in an object shape's list.
    pub(super) fn raw(self) -> u32 {
        self.0
    }

    pub(super) fn from_raw(word: u32) -> Binders {
        Binders(word)
    }
}

/// The most parts that a type's lifetimes are looked for in.
const PARTS: u32 = 1 << 12;

struct Walk<'a> {
    types: &'a Types,
    left: u32,
    path: Vec<u32>,
    /// The binder's lifetimes in the order met.
    met: Vec<u32>,
    out: Vec<u32>,
}

impl Types {
    /// How many lifetimes a binder with word `word` has.
    pub fn binder_count(&self, word: Binders) -> u32 {
        match word.is_listed() {
            false => word.0,
            true => self.binder_words(word)[0],
        }
    }

    /// The words that tell binder word `word` from others in any crate.
    pub fn binder_words(&self, word: Binders) -> &[u32] {
        match word.is_listed() {
            false => &[],
            true => self.list(List(word.0 & !LISTED)),
        }
    }

    /// The word of a crate's binder.
    pub fn binder_of(&mut self, binder: &Binder) -> Binders {
        match binder {
            &Binder::Declared(count) => Binders::declared(count),
            Binder::Places(places) => self.intern_binder(places),
        }
    }

    /// Binder word `word` of table `from` in this table.
    pub fn binder_from(&mut self, from: &Types, word: Binders) -> Binders {
        match word.is_listed() {
            false => word,
            true => self.intern_binder(from.binder_words(word)),
        }
    }

    /// Object shape `words` of table `from` in this table.
    pub fn shape_from(&mut self, from: &Types, words: &[u32]) -> List {
        let binders = self.binder_from(from, Binders(words[1])).0;
        if binders == words[1] {
            return self.intern_list(words);
        }
        let mut words = words.to_vec();
        words[1] = binders;
        self.intern_list(&words)
    }

    /// The binder word of callable type `ty`: a function pointer's or an
    /// object's.
    fn binder(&self, ty: TyId) -> Binders {
        match self.kind(ty) {
            TyKind::Function { binders, .. } => binders,
            TyKind::Dynamic { shape, .. } => Binders(self.list(shape)[1]),
            _ => Binders::NONE,
        }
    }

    /// The word of `ty` with its regions erased, by its list; `None` if it
    /// has none or one already.
    pub(super) fn erased_binder(&self, ty: TyId) -> Option<Vec<u32>> {
        let word = self.binder(ty);
        (!word.is_none() && !word.is_listed()).then(|| self.binding(ty))
    }

    /// Interns the list `binding` of an erased binder.
    pub(super) fn intern_binder(&mut self, binding: &[u32]) -> Binders {
        match binding {
            [0, ..] => Binders::NONE,
            _ => Binders(LISTED | self.intern_list(binding).0),
        }
    }

    /// The word of the list `binding` if it is interned.
    pub(super) fn find_binder(&self, binding: &[u32]) -> Option<Binders> {
        match binding {
            [0, ..] => Some(Binders::NONE),
            _ => self.find_list(binding).map(|list| Binders(LISTED | list.0)),
        }
    }

    /// Whether callable types `a` and `b`, one of whose regions may be
    /// erased, bind lifetimes in the same places. While typing, where erased
    /// types say nothing about them, any two do.
    pub fn same_binding(&self, a: TyId, b: TyId) -> bool {
        if a == b || !self.keeps_binders() {
            return true;
        }
        let [x, y] = [a, b].map(|t| self.binder(t));
        if x == y && (x.is_none() || x.is_listed()) {
            return true;
        }
        if x.is_listed() && y.is_listed() {
            return false;
        }
        // Where a projection is, its value's lifetimes are not known.
        if self.has_projections(a) || self.has_projections(b) {
            return self.binder_count(x) == self.binder_count(y);
        }
        self.binding(a) == self.binding(b)
    }

    /// Whether object shapes `s` and `t` agree but for their binders, which
    /// region erasure clears for the typer ([`Types::erased_shape`]: a
    /// closure over `&dyn Fn(&str) -> usize` meets its erased
    /// `FnOnce<(&dyn Fn(&str) -> usize,)>` application). Later an erased
    /// one's has as many lifetimes as another's.
    pub fn same_erased_shape(&self, s: List, t: List) -> bool {
        if s == t {
            return true;
        }
        let (x, y) = (self.list(s), self.list(t));
        let (p, q) = (Binders(x[1]), Binders(y[1]));
        let binders = !self.keeps_binders()
            || !(p.is_listed() && q.is_listed()) && self.binder_count(p) == self.binder_count(q);
        binders && x.len() == y.len() && x[0] == y[0] && x[2..] == y[2..]
    }

    /// Whether objects `a` and `b` have one principal, equalities and auto
    /// traits, and binders that agree ([`Types::same_binding`]).
    pub fn same_object(&self, a: TyId, b: TyId) -> bool {
        let (TyKind::Dynamic { shape: s, .. }, TyKind::Dynamic { shape: t, .. }) =
            (self.kind(a), self.kind(b))
        else {
            return false;
        };
        let (x, y) = (self.list(s), self.list(t));
        x.len() == y.len() && x[0] == y[0] && x[2..] == y[2..] && self.same_binding(a, b)
    }

    /// The list of `ty`'s binder ([the module's](self)).
    pub fn binding(&self, ty: TyId) -> Vec<u32> {
        let word = self.binder(ty);
        if word.is_listed() {
            return self.binder_words(word).to_vec();
        }
        let mut walk = Walk {
            types: self,
            left: PARTS,
            path: Vec::new(),
            met: Vec::new(),
            out: vec![0],
        };
        if !word.is_none() {
            walk.callable(ty);
        }
        walk.out[0] = walk.met.len() as u32;
        walk.out
    }
}

impl Walk<'_> {
    /// The parts of callable type `ty` under its binder.
    fn callable(&mut self, ty: TyId) {
        match self.types.kind(ty) {
            TyKind::Function { params, result, .. } => {
                let count = self.each(0, params, 0);
                self.part(count, result, 0);
            }
            TyKind::Dynamic { args, targs, .. } => {
                let count = self.regions(args, 0);
                self.each(count, targs, 0);
            }
            _ => {}
        }
    }

    /// The parts `list`, the first of which is number `from`; the number
    /// after the last.
    fn each(&mut self, from: u32, list: List, depth: u32) -> u32 {
        let list = self.types.list(list);
        for (at, &t) in list.iter().enumerate() {
            self.part(from + at as u32, t, depth);
        }
        from + list.len() as u32
    }

    fn regions(&mut self, list: List, depth: u32) -> u32 {
        let list = self.types.list(list);
        for (at, &raw) in list.iter().enumerate() {
            self.region(at as u32, Region::from_raw(raw), depth);
        }
        list.len() as u32
    }

    /// Part `at` of the type at the path, region `r`, `depth` binders down.
    fn region(&mut self, at: u32, r: Region, depth: u32) {
        let Some((_, own)) = r.as_bound().filter(|&(up, _)| up == depth) else {
            return;
        };
        let number = match self.met.iter().position(|&i| i == own) {
            Some(number) => number,
            None => {
                self.met.push(own);
                self.met.len() - 1
            }
        };
        self.out.push(self.path.len() as u32 + 1);
        self.out.extend_from_slice(&self.path);
        self.out.extend([at, number as u32]);
    }

    /// Part `at` of the type at the path, type `t`, `depth` binders down.
    fn part(&mut self, at: u32, t: TyId, depth: u32) {
        if self.left == 0 || !self.types.has_regions(t) {
            return;
        }
        self.left -= 1;
        self.path.push(at);
        match self.types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                self.region(0, region, depth);
                self.part(1, referent, depth);
            }
            TyKind::Function { params, result, .. } => {
                let count = self.each(0, params, depth + 1);
                self.part(count, result, depth + 1);
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let inner = depth + self.types.object_level(self.types.list(shape));
                let count = self.regions(args, inner);
                let count = self.each(count, targs, inner);
                self.region(count, region, depth);
            }
            TyKind::Adt { args, targs, .. } => {
                let count = self.regions(args, depth);
                self.each(count, targs, depth);
            }
            TyKind::FnItem { targs, .. } | TyKind::Closure { targs, .. } => {
                self.each(0, targs, depth);
            }
            TyKind::Tuple(items) => {
                self.each(0, items, depth);
            }
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. }
            | TyKind::Pointer { pointee: elem, .. } => self.part(0, elem, depth),
            // What a projection is, its lifetimes do not tell.
            TyKind::Projection { .. }
            | TyKind::Opaque { .. }
            | TyKind::Never
            | TyKind::Prim(_)
            | TyKind::Foreign { .. }
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => {}
        }
        self.path.pop();
    }
}
