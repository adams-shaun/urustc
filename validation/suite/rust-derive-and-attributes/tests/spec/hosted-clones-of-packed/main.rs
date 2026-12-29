//! `Clone` derived for a packed struct copies each field out and clones the
//! copy, since no reference to the field may exist. A type parameter must
//! therefore be `Copy`.

use std::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(C, packed)]
struct Header<T, const N: usize> {
    kind: u8,
    value: T,
    rest: [u16; N],
}

#[derive(Clone)]
#[repr(packed(2))]
struct Pair<T>(u8, T, Noisy);

#[derive(Clone)]
#[repr(packed)]
struct Marker<T>(PhantomData<T>);

#[derive(Copy)]
struct Noisy;

impl Clone for Noisy {
    fn clone(&self) -> Noisy {
        println!("cloned");
        Noisy
    }
}

#[cfg(NOT_COPY)]
#[derive(Clone)]
#[repr(packed)]
struct Bad(u8, String);

fn main() {
    let header = Header {
        kind: 1,
        value: 9u64,
        rest: [1, 2, 3],
    };
    let copy = Clone::clone(&header);
    println!("{:?} {}", copy, copy == header);
    let Pair(number, letter, _) = Pair(1, 'c', Noisy).clone();
    println!("{number} {letter}");
    let _ = Marker(PhantomData::<u8>).clone();
    #[cfg(GENERIC)]
    let _ = Marker(PhantomData::<String>).clone();
}
