//! Only a repeat count may name a `Self` whose type has parameters. The
//! length of an array type, a const argument and a discriminant may not.
#![allow(dead_code, const_evaluatable_unchecked)]

struct Holder<T>(T);
struct Text<'a>(&'a str);
struct Count<const N: usize>;

trait Length {
    const LEN: usize;
}

impl<T> Length for Holder<T> {
    const LEN: usize = 2;
}

impl<T> Holder<T> {
    fn repeated() -> usize {
        [0u8; {
            let _none: Option<&Self> = None;
            3
        }]
            .len()
    }

    // This `Self` has no parameters of the outer impl.
    fn inner() -> [u8; {
        struct Inner(u16);
        impl Inner {
            const SIZE: usize = size_of::<Self>();
        }
        Inner::SIZE
    }] {
        [1; 2]
    }

    #[cfg(ARGUMENT)]
    fn bad(_: [u8; size_of::<&Self>()]) {}
    #[cfg(LOCAL)]
    fn bad() {
        let _bytes: [u8; {
            let _none: Option<&Self> = None;
            3
        }] = [0; 3];
    }
    #[cfg(CONST_ARGUMENT)]
    fn bad() -> Count<{ align_of::<&Self>() }> {
        loop {}
    }
    #[cfg(TRAIT_CONSTANT)]
    fn bad() -> [u8; <Self as Length>::LEN] {
        [0; 2]
    }
    #[cfg(NESTED)]
    fn bad() -> usize {
        [0u8; {
            let bytes: [u8; {
                let _none: Option<&Self> = None;
                3
            }] = [0; 3];
            bytes.len()
        }]
            .len()
    }
}

impl Holder<u8> {
    fn concrete() -> [u8; size_of::<Self>()] {
        [9]
    }
}

impl<'a> Text<'a> {
    #[cfg(LIFETIME)]
    fn bad() -> [u8; {
        let _none: Option<Self> = None;
        3
    }] {
        [0; 3]
    }
}

#[repr(u8)]
enum Plain {
    First = {
        let _none: Option<&Self> = None;
        4
    },
}

#[cfg(DISCRIMINANT)]
#[repr(u8)]
enum Bad<T> {
    First(T) = {
        let _none: Option<&Self> = None;
        4
    },
}

#[cfg(FIELD)]
struct Bad<T>(
    T,
    [u8; {
        let _none: Option<&Self> = None;
        4
    }],
);

fn main() {
    println!(
        "{} {:?}",
        Holder::<String>::repeated(),
        Holder::<u8>::inner()
    );
    println!("{:?} {}", Holder::<u8>::concrete(), Plain::First as u8);
}
