//! What the typing of a body may add to, table by table.
//!
//! A body typed on a thread of its own leaves its results in the thread's
//! copy of the context. The crate's context takes over those that it knows
//! how to renumber. For any other table that grew, the body is typed again
//! in its turn. [`census!`] has each table's owner say which it is, and a
//! table that no one placed does not compile.

use crate::memo::{Memo, Shared};
use crate::names::{FxMap, FxSet};
use std::sync::Arc;

/// How much was added to a table. Whatever adds to it changes this.
pub(super) trait Extent {
    fn extent(&self) -> u64;

    /// How much the table holds.
    #[cfg(test)]
    fn size(&self) -> u64 {
        self.extent()
    }
}

/// A copy-on-write heap value shared across ahead-of-turn snapshots and worker
/// threads. Reading is zero-copy; mutating clones only when shared.
#[derive(Debug)]
pub struct SharedBox<T>(Arc<T>);

impl<T> SharedBox<T> {
    pub fn new(value: T) -> Self {
        SharedBox(Arc::new(value))
    }
}

impl<T: Default> Default for SharedBox<T> {
    fn default() -> Self {
        SharedBox(Arc::new(T::default()))
    }
}

impl<T> Clone for SharedBox<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        SharedBox(Arc::clone(&self.0))
    }
}

impl<T> std::ops::Deref for SharedBox<T> {
    type Target = T;

    #[inline(always)]
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> SharedBox<T> {
    /// Leaves the value to the other copies.
    #[cold]
    #[inline(never)]
    fn unshare(&mut self) {
        self.0 = Arc::new(T::clone(&self.0));
    }
}

impl<T: Clone> std::ops::DerefMut for SharedBox<T> {
    /// (`Arc::make_mut` does the same in twice the instructions, and the
    /// declarations of a small crate's imports come here 20 000 times.)
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        if Arc::strong_count(&self.0) != 1 {
            self.unshare();
        }
        Arc::get_mut(&mut self.0).expect("nothing else has the value")
    }
}

impl<'t, T> IntoIterator for &'t SharedBox<T>
where
    &'t T: IntoIterator,
{
    type Item = <&'t T as IntoIterator>::Item;
    type IntoIter = <&'t T as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        (**self).into_iter()
    }
}

impl<T: Extent> Extent for SharedBox<T> {
    fn extent(&self) -> u64 {
        (**self).extent()
    }

    #[cfg(test)]
    fn size(&self) -> u64 {
        (**self).size()
    }
}

impl<C: Counted> Counted for SharedBox<C> {
    fn count(&self, census: &mut Census) {
        C::count(self, census);
    }

    #[cfg(test)]
    fn sizes(&self, to: &mut Vec<(&'static str, u64)>) {
        C::sizes(self, to);
    }
}

/// A table whose rows change in place. Any access that may change it counts
/// as an addition.
#[derive(Clone, Debug, Default)]
pub struct Tracked<T> {
    table: T,
    accesses: u32,
}

impl<T> Tracked<T> {
    /// The table, for a change that a body's results state.
    pub(super) fn stated(&mut self) -> &mut T {
        &mut self.table
    }
}

impl<T> From<T> for Tracked<T> {
    fn from(table: T) -> Self {
        Tracked { table, accesses: 0 }
    }
}

impl<T> std::ops::Deref for Tracked<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.table
    }
}

impl<T> std::ops::DerefMut for Tracked<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.accesses = self.accesses.wrapping_add(1);
        &mut self.table
    }
}

impl<'t, T> IntoIterator for &'t Tracked<T>
where
    &'t T: IntoIterator,
{
    type Item = <&'t T as IntoIterator>::Item;
    type IntoIter = <&'t T as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.table.into_iter()
    }
}

impl<T: Extent> Extent for Tracked<T> {
    fn extent(&self) -> u64 {
        u64::from(self.accesses)
    }

    #[cfg(test)]
    fn size(&self) -> u64 {
        self.table.size()
    }
}

/// The extents of the tables that no thread's results are taken from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Census {
    /// Those whose indices results name: the order in which bodies added to
    /// one shows in what later bodies leave.
    pub numbers: u64,
    /// The others.
    pub guarded: u64,
}

impl Census {
    pub fn number(&mut self, table: &impl Extent) {
        self.numbers = mix(self.numbers, table.extent());
    }

    pub fn guard(&mut self, table: &impl Extent) {
        self.guarded = mix(self.guarded, table.extent());
    }
}

fn mix(sum: u64, extent: u64) -> u64 {
    (sum.rotate_left(5) ^ extent).wrapping_mul(0xf135_7aea_2e62_a9c5)
}

/// A structure whose tables [`census!`] places.
pub(super) trait Counted {
    fn count(&self, census: &mut Census);

    /// The name and size of each table that is not dropped or a view's.
    #[cfg(test)]
    fn sizes(&self, to: &mut Vec<(&'static str, u64)>);
}

impl<C: Counted> Counted for Box<C> {
    fn count(&self, census: &mut Census) {
        C::count(self, census);
    }

    #[cfg(test)]
    fn sizes(&self, to: &mut Vec<(&'static str, u64)>) {
        C::sizes(self, to);
    }
}

/// Places each field of a structure:
/// - `carried`: a body's results, which [`super::ahead`] takes over;
/// - `dropped`: answers that are found again where they are missing;
/// - `views`: written for a printed view alone, which one thread types;
/// - `nested`: a structure with a census of its own;
/// - `numbers` and `guarded`: as in [`Census`].
macro_rules! census {
    ($name:ty { $(carried: $($c:ident)*;)? $(dropped: $($d:ident)*;)? $(views: $($v:ident)*;)?
        $(nested: $($s:ident)*;)? $(numbers: $($n:ident)*;)? $(guarded: $($g:ident)*;)? }) => {
        impl $crate::types::extent::Counted for $name {
            #[allow(unused_variables, reason = "a structure may lack a group")]
            fn count(&self, census: &mut $crate::types::extent::Census) {
                let Self {
                    $($($c: _,)*)? $($($d: _,)*)? $($($v: _,)*)? $($($s,)*)? $($($n,)*)? $($($g,)*)?
                } = self;
                $($($crate::types::extent::Counted::count($s, census);)*)?
                $($(census.number($n);)*)?
                $($(census.guard($g);)*)?
            }

            #[cfg(test)]
            #[allow(unused_variables, reason = "a structure may have caches only")]
            fn sizes(&self, to: &mut Vec<(&'static str, u64)>) {
                $($(to.push((stringify!($c), $crate::types::extent::Extent::size(&self.$c)));)*)?
                $($($crate::types::extent::Counted::sizes(&self.$s, to);)*)?
                $($(to.push((stringify!($n), $crate::types::extent::Extent::size(&self.$n)));)*)?
                $($(to.push((stringify!($g), $crate::types::extent::Extent::size(&self.$g)));)*)?
            }
        }
    };
}
pub(super) use census;

macro_rules! lengths {
    ($([$($p:ident)*] $table:ty;)*) => {
        $(impl<$($p),*> Extent for $table {
            fn extent(&self) -> u64 {
                self.len() as u64
            }
        })*
    };
}
lengths! {
    [T] Vec<T>;
    [T] [T];
    [K V] FxMap<K, V>;
    [T] FxSet<T>;
    [] String;
}

macro_rules! numbers {
    ($($number:ty)*) => {
        $(impl Extent for $number {
            fn extent(&self) -> u64 {
                *self as u64
            }
        })*
    };
}
numbers! { bool u8 u16 u32 u64 usize }

impl<T> Extent for Option<T> {
    fn extent(&self) -> u64 {
        u64::from(self.is_some())
    }
}

impl<T: Extent + ?Sized> Extent for Box<T> {
    fn extent(&self) -> u64 {
        (**self).extent()
    }
}

impl<T> Extent for Arc<T> {
    fn extent(&self) -> u64 {
        Arc::as_ptr(self) as usize as u64
    }
}

impl<T: Extent> Extent for Shared<T> {
    fn extent(&self) -> u64 {
        self.borrow().extent()
    }
}

impl<K, V> Extent for Memo<K, V> {
    fn extent(&self) -> u64 {
        self.len() as u64
    }
}

impl<const N: usize> Extent for [u32; N] {
    fn extent(&self) -> u64 {
        self.iter().fold(0, |sum, &word| mix(sum, u64::from(word)))
    }
}

impl<A: Extent, B: Extent> Extent for (A, B) {
    fn extent(&self) -> u64 {
        mix(self.0.extent(), self.1.extent())
    }
}

impl<A: Extent, B: Extent, C: Extent> Extent for (A, B, C) {
    fn extent(&self) -> u64 {
        mix(mix(self.0.extent(), self.1.extent()), self.2.extent())
    }
}

impl Extent for &str {
    fn extent(&self) -> u64 {
        self.len() as u64
    }
}

impl Extent for std::ops::Range<u32> {
    fn extent(&self) -> u64 {
        (self.start, self.end).extent()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Tables {
        results: Vec<u8>,
        memo: FxMap<u32, u32>,
        rows: Tracked<Vec<u8>>,
        seen: Shared<FxMap<u32, ()>>,
        flag: bool,
    }

    census!(Tables {
        carried: results;
        dropped: memo;
        numbers: rows;
        guarded: seen flag;
    });

    fn of(tables: &Tables) -> Census {
        let mut census = Census::default();
        tables.count(&mut census);
        census
    }

    #[test]
    fn a_census_sees_what_its_tables_gain() {
        let mut tables = Tables::default();
        let empty = of(&tables);
        tables.results.push(1);
        tables.memo.insert(1, 1);
        assert_eq!(of(&tables), empty);
        tables.seen.borrow_mut().insert(1, ());
        let seen = of(&tables);
        assert_ne!(seen.guarded, empty.guarded);
        tables.flag = true;
        assert_ne!(of(&tables).guarded, seen.guarded);
        assert_eq!(of(&tables).numbers, empty.numbers);
        tables.rows.push(1);
        let pushed = of(&tables);
        assert_ne!(pushed.numbers, empty.numbers);
        assert_eq!(tables.rows[0], 1);
        assert_eq!(of(&tables), pushed);
        tables.rows[0] = 2;
        assert_ne!(of(&tables).numbers, pushed.numbers);
    }
}
