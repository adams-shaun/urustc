//! A repeat count may name the generic type of its impl, as long as its value
//! is the same for every argument.
#![allow(const_evaluatable_unchecked, dead_code)]

use std::marker::PhantomData;

struct Cell<T>(u8, T);

struct Pointer<T>(*const T, PhantomData<T>);

trait Kind {
    const KIND: usize;
}

impl Kind for u64 {
    const KIND: usize = 4;
}

const fn size<T>() -> usize {
    size_of::<T>()
}

impl<T> Cell<T> {
    const THREE: usize = 3;
    const SIZE: usize = size_of::<T>();
    const THIN: usize = size_of::<*const T>();

    fn constant() -> usize {
        [5u8; Self::THREE].len()
    }

    fn local() -> usize {
        [5u8; {
            let reference: Option<&Self> = None;
            reference.is_none() as usize + 5
        }]
            .len()
    }

    fn pointers() -> bool {
        let thin = [5u8; Self::THIN];
        thin.len() == size_of::<usize>() && [0u8; size_of::<&Self>()].len() == thin.len()
    }

    #[cfg(SIZE)]
    fn size() -> usize {
        [5u8; size_of::<Self>()].len()
    }
    #[cfg(ASSOCIATED)]
    fn associated() -> usize {
        [5u8; Self::SIZE].len()
    }
    #[cfg(ALIGNMENT)]
    fn alignment() -> usize {
        [5u8; align_of::<Self>()].len()
    }
    #[cfg(OFFSET)]
    fn offset() -> usize {
        [5u8; std::mem::offset_of!(Self, 0)].len()
    }
    // A local needs a layout, whatever its value.
    #[cfg(STORAGE)]
    fn storage() -> usize {
        [5u8; {
            let value: Option<Self> = None;
            std::mem::forget(value);
            3
        }]
            .len()
    }
    #[cfg(FUNCTION)]
    const CALLED: usize = size::<T>();
    #[cfg(FUNCTION)]
    fn function() -> usize {
        [5u8; Self::CALLED].len()
    }
}

impl<T: Kind> Pointer<T> {
    const KIND: usize = T::KIND;

    fn sized() -> bool {
        [5u8; size_of::<Self>()].len() == size_of::<usize>()
    }

    #[cfg(TRAIT)]
    fn kind() -> usize {
        [5u8; Self::KIND].len()
    }
}

struct Row<const N: usize>;

impl<const N: usize> Row<N> {
    const LENGTH: usize = N;

    #[cfg(LENGTH_PARAMETER)]
    fn length() -> usize {
        [5u8; Self::LENGTH].len()
    }
}

fn main() {
    println!("{} {}", Cell::<u64>::constant(), Cell::<String>::pointers());
    println!("{} {}", Pointer::<u64>::sized(), Pointer::<u64>::KIND);
    println!("{}", Cell::<String>::local());
    println!("{} {}", Cell::<u16>::SIZE, Row::<7>::LENGTH);
}
