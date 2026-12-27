//! The types that one thread interned, carried into the crate's table.
//!
//! Threads that type bodies intern into their own copies of the table, so
//! they number the same type differently. Each thread types its bodies in
//! the crate's order, and they are carried over in that order. What a body
//! interns first in the crate it therefore also interns first on its
//! thread: interning a thread's new types again, in their order, gives each
//! the number that it has when one thread types everything.
//!
//! Region variables are numbered per body, so they are the same on every
//! thread. A region list and a type list with the same words are one list of
//! the table, so each use of a list says which it is.

use super::{List, Mark, Region, TyId, TyKind, Types};
use crate::names::{FxMap, NONE};
use crate::types::generated::VALUE_REGION;
use crate::types::quantified::EXISTENTIAL;

/// Something done to each number that a type or a record holds.
pub trait Numbers {
    fn ty(&mut self, ty: &mut TyId);
    /// A list of types, of regions, and of a trait object's shape.
    fn types(&mut self, list: &mut List);
    fn regions(&mut self, list: &mut List);
    fn shape(&mut self, list: &mut List);
    fn region(&mut self, region: &mut Region);
    fn value(&mut self, value: &mut u32);
    fn closure(&mut self, id: &mut u32);
}

impl TyKind {
    /// Passes each number that the kind holds to `to`.
    pub fn numbers(&mut self, to: &mut impl Numbers) {
        match self {
            TyKind::Never | TyKind::Prim(_) | TyKind::Param { .. } | TyKind::Foreign { .. } => {}
            TyKind::Tuple(items) => to.types(items),
            TyKind::Array { elem: ty, .. }
            | TyKind::Slice(ty)
            | TyKind::Pointer { pointee: ty, .. }
            | TyKind::ConstParam { ty, .. }
            | TyKind::Pattern { base: ty, .. } => to.ty(ty),
            TyKind::ArrayN { elem, len } => {
                to.ty(elem);
                to.ty(len);
            }
            TyKind::ConstValue { ty, value } => {
                to.ty(ty);
                to.value(value);
            }
            TyKind::Reference {
                region, referent, ..
            } => {
                to.region(region);
                to.ty(referent);
            }
            TyKind::Function { params, result, .. } => {
                to.types(params);
                to.ty(result);
            }
            TyKind::FnItem {
                sig, args, targs, ..
            } => {
                to.ty(sig);
                to.regions(args);
                to.types(targs);
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. } => {
                to.regions(args);
                to.types(targs);
            }
            TyKind::Closure { id, args, targs } => {
                to.closure(id);
                to.regions(args);
                to.types(targs);
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                to.shape(shape);
                to.regions(args);
                to.types(targs);
                to.region(region);
            }
        }
    }
}

/// The next numbers when the typing of a body begins: of the closures and of
/// the marks of generated values
/// ([`ValueRegions`](crate::types::generated::ValueRegions)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Begin {
    pub closure: u32,
    pub value: u32,
}

/// What a body added to its thread's table.
#[derive(Clone, Debug, Default)]
pub struct Added {
    kinds: Vec<(TyKind, u8)>,
    lists: Vec<u32>,
    values: Vec<[u32; 4]>,
    /// Whether there was a trait object by then ([`Types::objects`]).
    objects: bool,
}

impl Types {
    /// What was interned since `mark`.
    pub fn added(&self, mark: Mark) -> Added {
        let flags = &self.flags[mark.kinds..];
        Added {
            kinds: (self.kinds[mark.kinds..].iter().copied())
                .zip(flags.iter().copied())
                .collect(),
            lists: self.lists[mark.lists..].to_vec(),
            values: self.values[mark.values..].to_vec(),
            objects: self.objects,
        }
    }

    /// The type `kind`, which has the flags `flags` when it is new. Those of
    /// a body's types may have changed since they were interned.
    fn carry(&mut self, kind: TyKind, flags: u8) -> TyId {
        let known = self.kinds.len();
        let id = self.intern(kind);
        if self.kinds.len() > known {
            self.flags[id as usize] = flags;
        }
        id
    }
}

/// What one thread's table holds beyond the state it was copied from, and
/// the numbers of that in the crate's table.
pub struct Carried {
    /// The extents and the next numbers of the common state.
    common: Mark,
    first: Begin,
    lists: Vec<u32>,
    values: Vec<u32>,
    /// Per type its number, or [`NONE`] for one that the crate's table does
    /// not hold: a body that was typed again there may have made it here.
    types: Vec<TyId>,
    type_lists: FxMap<List, List>,
    /// The body being carried: its first numbers here and there.
    from: Begin,
    to: Begin,
}

impl Carried {
    /// For a thread that copies `types` before its first body.
    pub fn new(types: &Types, first: Begin) -> Self {
        Carried {
            common: types.mark(),
            first,
            lists: Vec::new(),
            values: Vec::new(),
            types: Vec::new(),
            type_lists: FxMap::default(),
            from: first,
            to: first,
        }
    }

    /// Takes over what a body added that was typed again in `types`, of
    /// which the thread's later bodies may name what `types` holds too. Its
    /// closures and marks may have come in another order.
    pub fn typed_again(&mut self, types: &mut Types, added: &Added) {
        let mark = types.mark();
        let none = Begin {
            closure: NONE,
            value: NONE,
        };
        self.extend(types, added, none, none);
        for &(mut kind, _) in &added.kinds {
            let known = self.names(types, &mut |known| kind.numbers(known));
            let id = known.then(|| {
                kind.numbers(&mut Renumber(self, types));
                types.known(kind)
            });
            self.types.push(id.flatten().unwrap_or(NONE));
        }
        // Lists alone were interned.
        types.rollback_grown(mark);
        self.type_lists
            .retain(|_, list| (list.0 as usize) < mark.lists);
    }

    /// Interns what a body added in `types`. Its first numbers were `from`
    /// and are `to`. Does nothing and returns false if one of the types, or
    /// what `also` passes on, names what the crate's table does not hold.
    pub fn carry(
        &mut self,
        types: &mut Types,
        added: &Added,
        (from, to): (Begin, Begin),
        also: &mut dyn FnMut(&mut Known<'_>),
    ) -> bool {
        let (lists, values) = (self.lists.len(), self.values.len());
        self.extend(types, added, from, to);
        let known = self.types.len();
        // What precedes a type of the body among them is known by its turn.
        self.types.resize(known + added.kinds.len(), 0);
        let named = self.names(types, &mut |known| {
            for &(mut kind, _) in &added.kinds {
                kind.numbers(known);
            }
            also(known);
        });
        self.types.truncate(known);
        types.objects |= named && added.objects;
        if !named {
            self.lists.truncate(lists);
            self.values.truncate(values);
        } else {
            for &(mut kind, flags) in &added.kinds {
                kind.numbers(&mut Renumber(self, types));
                let id = types.carry(kind, flags);
                self.types.push(id);
            }
        }
        named
    }

    fn extend(&mut self, types: &mut Types, added: &Added, from: Begin, to: Begin) {
        (self.from, self.to) = (from, to);
        self.lists.extend_from_slice(&added.lists);
        self.values
            .extend(added.values.iter().map(|&words| types.intern_value(words)));
    }

    /// Whether everything that `each` passes on has a number in `types`.
    fn names(&self, types: &Types, each: &mut dyn FnMut(&mut Known<'_>)) -> bool {
        let mut known = Known(self, types, true);
        each(&mut known);
        known.2
    }

    /// The words of the thread's list `list`.
    fn words<'t>(&'t self, types: &'t Types, list: List) -> &'t [u32] {
        match (list.0 as usize).checked_sub(self.common.lists) {
            None => types.list(list),
            Some(at) => &self.lists[at + 1..][..self.lists[at] as usize],
        }
    }

    /// The number of variable or closure `number`, of which the common state
    /// has those below `first` and the body those from `from` on.
    fn shifted(number: u32, first: u32, from: u32, to: u32) -> Option<u32> {
        match number {
            _ if number < first || number == NONE => Some(number),
            _ if number >= from => Some(number - from + to),
            _ => None,
        }
    }

    /// Only the marks of generated values are numbered across bodies.
    fn region(&self, region: Region) -> Option<Region> {
        let (first, from, to) = (self.first.value, self.from.value, self.to.value);
        match region.as_var() {
            Some(id @ VALUE_REGION..EXISTENTIAL) => {
                Self::shifted(id - VALUE_REGION, first, from, to)
                    .map(|mark| Region::var(VALUE_REGION + mark))
            }
            _ => Some(region),
        }
    }

    fn closure(&self, id: u32) -> Option<u32> {
        Self::shifted(id, self.first.closure, self.from.closure, self.to.closure)
    }

    fn ty(&self, ty: TyId) -> Option<TyId> {
        match (ty as usize).checked_sub(self.common.kinds) {
            Some(at) if ty != NONE => self.types.get(at).copied().filter(|&ty| ty != NONE),
            _ => Some(ty),
        }
    }
}

/// Whether all numbers it was passed are known in the crate's table.
pub struct Known<'c>(&'c Carried, &'c Types, bool);

impl Numbers for Known<'_> {
    fn ty(&mut self, ty: &mut TyId) {
        self.2 &= self.0.ty(*ty).is_some();
    }

    fn types(&mut self, list: &mut List) {
        let words = self.0.words(self.1, *list);
        self.2 &= words.iter().all(|&ty| self.0.ty(ty).is_some());
    }

    fn regions(&mut self, list: &mut List) {
        let words = self.0.words(self.1, *list);
        self.2 &= words
            .iter()
            .all(|&raw| self.0.region(Region::from_raw(raw)).is_some());
    }

    fn shape(&mut self, _: &mut List) {}

    fn region(&mut self, region: &mut Region) {
        self.2 &= self.0.region(*region).is_some();
    }

    fn value(&mut self, _: &mut u32) {}

    fn closure(&mut self, id: &mut u32) {
        self.2 &= self.0.closure(*id).is_some();
    }
}

/// Puts the numbers of the crate's table in place of the thread's, all of
/// which [`Known`] was passed before.
pub struct Renumber<'c>(pub &'c mut Carried, pub &'c mut Types);

const KNOWN: &str = "a number that the crate's table has";

impl Numbers for Renumber<'_> {
    fn ty(&mut self, ty: &mut TyId) {
        *ty = self.0.ty(*ty).expect(KNOWN);
    }

    fn types(&mut self, list: &mut List) {
        if (list.0 as usize) < self.0.common.lists {
            return;
        }
        if let Some(&known) = self.0.type_lists.get(list) {
            *list = known;
            return;
        }
        let words = self.0.words(self.1, *list).iter();
        let words: Vec<TyId> = words.map(|&ty| self.0.ty(ty).expect(KNOWN)).collect();
        let new = self.1.intern_list(&words);
        self.0.type_lists.insert(*list, new);
        *list = new;
    }

    fn regions(&mut self, list: &mut List) {
        if (list.0 as usize) < self.0.common.lists {
            return;
        }
        let words = self.0.words(self.1, *list).iter();
        let words: Vec<u32> = words
            .map(|&raw| self.0.region(Region::from_raw(raw)).expect(KNOWN).raw())
            .collect();
        *list = self.1.intern_list(&words);
    }

    fn shape(&mut self, list: &mut List) {
        if list.0 as usize >= self.0.common.lists {
            let words = self.0.words(self.1, *list).to_vec();
            *list = self.1.intern_list(&words);
        }
    }

    fn region(&mut self, region: &mut Region) {
        *region = self.0.region(*region).expect(KNOWN);
    }

    fn value(&mut self, value: &mut u32) {
        if let Some(at) = (*value as usize).checked_sub(self.0.common.values) {
            *value = self.0.values[at];
        }
    }

    fn closure(&mut self, id: &mut u32) {
        *id = self.0.closure(*id).expect(KNOWN);
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    /// The types of a body whose next mark is `next`.
    fn body(types: &mut Types, body: u32, next: &mut Begin) -> TyId {
        // One that all bodies share, first interned by any of them.
        let shared = types.intern(TyKind::Slice(U8));
        let (a, b) = (Region::var(1), Region::var(2 + body % 2));
        let borrowed = types.intern(TyKind::Reference {
            mutable: false,
            region: a,
            referent: shared,
        });
        let len = types.const_value(USIZE, u128::from(body % 3) << 40);
        let array = types.array_of(borrowed, len);
        let own = types.intern(TyKind::Param {
            def: 900 + body,
            index: 0,
        });
        // The mark of a generated value, and one that no body numbers.
        next.value += 1;
        let mark = Region::var(crate::types::generated::VALUE_REGION + next.value - 1);
        let args = types.intern_list(&[a, b, mark, Region::AUTOREF].map(Region::raw));
        let targs = types.intern_list(&[array, own]);
        let def = 800 + body % 2;
        types.intern(TyKind::Adt { def, args, targs })
    }

    /// Every type with its lists written out, whose numbers may differ.
    fn written(types: &Types) -> Vec<String> {
        let list = |l: List| types.list(l).to_vec();
        (0..types.len() as TyId)
            .map(|id| match types.kind(id) {
                TyKind::Adt { def, args, targs } => {
                    format!("{def} {:?} {:?}", list(args), list(targs))
                }
                TyKind::Tuple(items) => format!("{:?}", list(items)),
                TyKind::ConstValue { ty, value } => format!("{ty} {}", types.value(value)),
                kind => format!("{kind:?}"),
            })
            .collect()
    }

    #[test]
    fn types_carried_from_threads_have_the_numbers_of_one_thread() {
        let begin = Begin::default();
        let mut common = Types::new();
        // Its words are those of a body's regions.
        common.tuple(&[1, 2]);
        let mut one = common.clone();
        let mut next = begin;
        let expected: Vec<TyId> = (0..12).map(|n| body(&mut one, n, &mut next)).collect();

        let mut all = common.clone();
        let mut threads: Vec<_> = (0..3)
            .map(|_| (common.clone(), begin, Carried::new(&common, begin)))
            .collect();
        let mut next = begin;
        for n in 0..12 {
            let (types, own, carried) = &mut threads[[0, 1, 1, 2, 0][n as usize % 5]];
            let (from, mark) = (*own, types.mark());
            let mut found = body(types, n, own);
            let added = types.added(mark);
            if n == 5 {
                // This one is typed again, with a type that its thread lacks.
                assert_eq!(body(&mut all, n, &mut next), expected[n as usize]);
                carried.typed_again(&mut all, &added);
                continue;
            }
            assert!(carried.carry(&mut all, &added, (from, next), &mut |_| ()));
            next.value += own.value - from.value;
            Numbers::ty(&mut Renumber(carried, &mut all), &mut found);
            assert_eq!(found, expected[n as usize], "body {n}");
        }
        assert_eq!(written(&all), written(&one));
    }

    #[test]
    fn a_body_that_names_an_object_type_says_so() {
        let begin = Begin::default();
        let mut all = Types::new();
        let mut types = all.clone();
        let mut carried = Carried::new(&all, begin);
        for named in [false, true] {
            let mark = types.mark();
            if named {
                let shape = types.intern_list(&[800, 0]);
                types.dynamic(shape, &[], &[], Region::var(1));
            }
            let added = types.added(mark);
            assert!(carried.carry(&mut all, &added, (begin, begin), &mut |_| ()));
            assert_eq!(all.objects, named);
        }
    }

    #[test]
    fn a_type_that_only_its_thread_has_is_not_carried() {
        let begin = Begin::default();
        let mut all = Types::new();
        let mut types = all.clone();
        let mut carried = Carried::new(&all, begin);
        let mark = types.mark();
        let lost = types.intern(TyKind::Slice(U8));
        carried.typed_again(&mut all, &types.added(mark));
        let mark = types.mark();
        types.tuple(&[lost, BOOL]);
        let known = written(&all);
        assert!(!carried.carry(&mut all, &types.added(mark), (begin, begin), &mut |_| ()));
        assert_eq!(written(&all), known);
    }
}
