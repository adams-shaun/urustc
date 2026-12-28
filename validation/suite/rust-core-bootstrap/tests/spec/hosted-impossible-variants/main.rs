//! A variant with a field of a type without values can't exist. It needs no
//! value of a niche before the first variant that does, or after the last,
//! and its discriminant is free for the niche of the enum's own tag, unless
//! the enum is `repr(C)`.

use std::convert::Infallible;
use std::mem::{Discriminant, MaybeUninit, discriminant};

type No = Infallible;

/// Five variants, of which the arguments say which can exist.
#[derive(Clone, Copy)]
enum Any5<A, B, C, D, E> {
    A(A),
    B(B),
    C(C),
    D(D),
    E(E),
}

use Any5::{A, B, C, D, E};

impl<A, B, C, D, E> Any5<A, B, C, D, E> {
    fn name(&self) -> char {
        match self {
            A(_) => 'a',
            B(_) => 'b',
            C(_) => 'c',
            D(_) => 'd',
            E(_) => 'e',
        }
    }
}

/// A size in units of the alignment, the same for every width of a pointer.
fn units<T>() -> usize {
    size_of::<T>() / align_of::<T>()
}

fn show<A, B, C, D, E>(values: &[Any5<A, B, C, D, E>]) {
    let twice = units::<Option<Option<Any5<A, B, C, D, E>>>>();
    print!("{} {twice}:", units::<Any5<A, B, C, D, E>>());
    for value in values {
        // Each name and discriminant is found in a way of its own.
        let same: Discriminant<_> = discriminant(value);
        let found = values.iter().filter(|v| discriminant(*v) == same).count();
        print!(
            " {}{found}{}",
            value.name(),
            u8::from(matches!(value, C(_)))
        );
    }
    println!();
}

/// Zero is no value of the tag, though it is `None`'s discriminant.
#[repr(u8)]
#[allow(dead_code)]
enum Free {
    Low = 1,
    High = 255,
    None(No) = 0,
}

#[repr(C)]
#[allow(dead_code)]
enum Foreign {
    Some,
    None(No),
}

#[repr(u8)]
#[allow(dead_code)]
enum Full {
    Zero,
    Never(No) = 1,
}

static WORDS: [Any5<(), No, &str, (), No>; 3] = [A(()), C("word"), D(())];
const FLAGS: [Any5<No, (), bool, No, ()>; 3] = [C(true), B(()), E(())];

fn main() {
    // The niche of a reference is one value, enough for one variant.
    show::<&u8, No, No, (), No>(&[A(&1), D(())]);
    show::<No, (), No, &u8, No>(&[B(()), D(&1)]);
    // Two others, or one beside a variant that can't exist, need a tag.
    show::<&u8, No, (), (), No>(&[A(&1), C(()), D(())]);
    show::<(), No, &u8, No, ()>(&[A(()), C(&1), E(())]);
    // A `bool` has niches for all.
    show::<No, bool, (), (), No>(&[B(true), B(false), C(()), D(())]);
    show::<(), No, bool, No, ()>(&[A(()), C(true), C(false), E(())]);
    show::<No, No, (), bool, No>(&[C(()), D(true), D(false)]);
    show::<(), No, char, (), No>(&[A(()), C('x'), D(())]);
    // Only one can exist, or none.
    show::<No, No, No, u16, No>(&[D(1)]);
    show::<No, No, No, No, No>(&[]);
    // One that can't exist keeps the room of its other fields.
    show::<(), (u32, No), (), No, No>(&[A(()), C(())]);
    show(&WORDS);
    show(&FLAGS);

    let sizes = [size_of::<Free>(), size_of::<Option<Option<Free>>>()];
    println!("{sizes:?}");
    println!("{}", size_of::<Option<Foreign>>() / size_of::<Foreign>());
    println!("{}", size_of::<Option<Full>>());
    // Zeros are a value of `Full`, and of no variant of `Free`.
    let full = unsafe { MaybeUninit::<Full>::zeroed().assume_init() };
    println!("{}", matches!(full, Full::Zero));
    println!("{}", None::<Free>.is_none() && Some(Free::High).is_some());
}
