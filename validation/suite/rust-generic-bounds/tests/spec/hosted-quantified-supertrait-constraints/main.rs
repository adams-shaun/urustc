//! `T: Owned<Error = Failed>` constrains the associated type that a
//! supertrait with a binder declares: `trait Owned: for<'a> Decode<'a>`. The
//! equality then holds at every lifetime, as `T: for<'a> Decode<'a, Error =
//! Failed>` says it.

use std::fmt::Debug;

trait Decode<'a>: Sized {
    type Error;
    fn decode(bytes: &'a [u8]) -> Result<Self, Self::Error>;
}

trait Owned: for<'a> Decode<'a> {}

/// The binder can be a where-clause's, and lie two supertraits away.
trait Stored: Owned {}

trait Kept
where
    for<'a> Self: Decode<'a>,
{
}

#[derive(Clone, Debug, PartialEq)]
struct Failed(usize);

#[derive(Debug)]
struct Byte(u8);

impl<'a> Decode<'a> for Byte {
    type Error = Failed;
    fn decode(bytes: &'a [u8]) -> Result<Byte, Failed> {
        match bytes {
            [one] => Ok(Byte(*one)),
            _ => Err(Failed(bytes.len())),
        }
    }
}

impl Owned for Byte {}
impl Stored for Byte {}
impl Kept for Byte {}

/// Its error borrows the input.
struct Name;

impl<'a> Decode<'a> for Name {
    type Error = &'a [u8];
    fn decode(bytes: &'a [u8]) -> Result<Name, &'a [u8]> {
        Err(bytes)
    }
}

impl Owned for Name {}

fn read<T: Owned<Error = Failed>>(bytes: &[u8]) -> Result<T, Failed> {
    T::decode(bytes)
}

fn stored<T>(bytes: &[u8]) -> usize
where
    T: Stored<Error = Failed>,
{
    T::decode(bytes).map_or_else(|Failed(count)| count, |_| 0)
}

fn kept(value: impl Kept<Error = Failed>, bytes: &[u8]) -> Option<Failed> {
    fn same<T: for<'a> Decode<'a, Error = Failed>>(_: &T, bytes: &[u8]) -> Option<Failed> {
        T::decode(bytes).err()
    }
    same(&value, bytes)
}

/// A bound on the item holds at every lifetime as well.
fn shown<T: Owned<Error: Debug + Clone>>(bytes: &[u8]) -> String {
    let error = T::decode(bytes).err();
    // A body infers the lifetime of `T::Error`.
    let copy: Option<T::Error> = error.clone();
    format!("{copy:?}")
}

#[cfg(value)]
fn value<T: Owned<Error = Failed>>(bytes: &[u8]) -> Result<T, usize> {
    T::decode(bytes)
}

#[cfg(implementation)]
fn implementation() {
    let _ = read::<Name>(&[]);
}

/// A signature does not infer it.
#[cfg(signature)]
fn signature<T: Owned>(error: T::Error) {
    drop(error);
}

#[cfg(borrowed)]
fn borrowed<T: Owned<Error = &'static [u8]>>(bytes: &[u8]) -> Option<&'static [u8]> {
    T::decode(bytes).err()
}

fn main() {
    println!(
        "{:?} {:?}",
        read::<Byte>(&[7]).map(|byte| byte.0),
        read::<Byte>(&[1, 2]).err()
    );
    println!("{} {}", stored::<Byte>(&[1, 2, 3]), stored::<Byte>(&[1]));
    println!("{:?}", kept(Byte(0), &[]));
    println!("{} {}", shown::<Byte>(&[4, 4]), shown::<Name>(&[4, 2]));
    #[cfg(borrowed)]
    println!("{:?}", borrowed::<Name>(&[1]));
    #[cfg(bound)]
    {
        fn named<T: Owned<Error: Default>>() {}
        named::<Name>();
        named::<Byte>();
    }
}
