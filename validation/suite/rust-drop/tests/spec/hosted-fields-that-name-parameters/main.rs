//! In a generic function a value's type can name a parameter and still hold an
//! associated type that is known: what its destruction needs is known too.

use std::fmt::Debug;

/// As `FlatMap` does, holds what the borrow becomes.
struct Hold<U: IntoIterator, F> {
    front: Option<U::IntoIter>,
    f: F,
}

enum Either<U: IntoIterator, F> {
    Items(U::IntoIter),
    #[allow(dead_code)]
    Other(F),
}

/// An iterator whose destructor reads what it borrows.
struct Loud<'a>(&'a u8);

impl Iterator for Loud<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        None
    }
}

impl Drop for Loud<'_> {
    fn drop(&mut self) {
        println!("read {}", self.0);
    }
}

/// `T` names no lifetime that a borrow of `rows` could have, and `F` may need to be
/// destroyed.
fn adapters<T: Copy + PartialEq + Debug, F: Fn(T) -> bool>(rows: &mut [[T; 2]; 2], t: T, f: F) {
    let mut cells = rows.iter().flat_map(|row| row).chain(None);
    let found = cells.any(|&cell| f(cell));
    rows[0][0] = t;
    let kept = f;
    let mut pairs = rows
        .iter_mut()
        .flat_map(|row| row)
        .map(|cell| (kept(*cell), cell));
    if let Some((true, cell)) = pairs.next() {
        *cell = t;
    }
    rows[0][1] = t;
    let boxed = Box::new(rows.iter().flat_map(|row| row.iter().copied()).peekable());
    rows[1][0] = t;
    #[cfg(used)]
    drop(boxed.count());
    println!("{found} {rows:?}");
}

/// What the function assumes of its parameters says what `flatten` holds.
fn assumed<I: Iterator<Item = usize> + Clone, G: Fn(usize) -> usize>(
    rows: &mut [[u8; 2]; 2],
    i: I,
    g: G,
) {
    let mut flat = i.clone().map(|n| &rows[n]).flatten();
    let first = flat.next().copied();
    rows[0][1] = 7;
    let mut zipped = i.clone().zip(rows.iter().flatten()).peekable();
    let second = zipped.peek().map(|&(n, &cell)| (n, cell));
    rows[0][0] = 8;
    let by = (0..2).map(g).map(|n| &rows[n]).flatten();
    let third = by.last().copied();
    rows[1][1] = 9;
    println!("{first:?} {second:?} {third:?} {rows:?}");
}

fn own<J>(v: &mut [u8; 2], j: J, k: J) {
    let held: Hold<&[u8; 2], J> = Hold {
        front: Some((&*v).into_iter()),
        f: j,
    };
    v[0] = 3;
    let either = (Either::<&[u8; 2], J>::Items(v.iter()), k);
    v[1] = 4;
    #[cfg(kept)]
    drop(held.front);
    println!("{v:?}");
}

/// Here a destructor that uses the borrow is part of the value.
fn loud<J>(mut n: u8, j: J) {
    {
        let held: Hold<Loud<'_>, J> = Hold {
            front: Some(Loud(&n)),
            f: j,
        };
        #[cfg(destroyed)]
        {
            n = 2;
        }
    }
    n += 1;
    println!("{n}");
}

fn main() {
    adapters(&mut [[1, 2], [3, 4]], 5u8, |cell| cell == 3);
    assumed(&mut [[1, 2], [3, 4]], 0..2, |n| 1 - n);
    own(&mut [1, 2], String::new(), "k".to_string());
    loud(1, String::new());
}
