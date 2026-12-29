//! Two impls are apart if a clause of one cannot hold for the other's types.
//! No crate writes an impl of `Sized`, so that there is none says nothing.
//! And the item of a trait's impl counts only if no other crate may add that
//! impl.

use std::vec::IntoIter;

trait Named {
    fn name(&self) -> String;
}

/// Every sized type; `str` and `Text` are not.
impl<T: ?Sized> Named for T
where
    T: Sized,
{
    fn name(&self) -> String {
        format!("{} bytes", size_of::<T>())
    }
}

impl Named for str {
    fn name(&self) -> String {
        format!("text {self}")
    }
}

struct Text {
    len: u32,
    bytes: [u8],
}

impl Named for Text {
    fn name(&self) -> String {
        format!("{} of {}", self.len, self.bytes.len())
    }
}

struct Count(u32);

impl Iterator for Count {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

trait Kind<A> {
    fn kind(self) -> &'static str;
}

trait Letters<A>: Iterator<Item = char> + Sized {}

impl<A> Letters<A> for IntoIter<char> {}

impl<A, T: Letters<A>> Kind<A> for T {
    fn kind(self) -> &'static str {
        match self.count() {
            0 => "no letters",
            _ => "letters",
        }
    }
}

/// `Count` is of this crate, so its items are numbers for good.
impl<A> Kind<A> for Count {
    fn kind(self) -> &'static str {
        match self.count() {
            0 => "no numbers",
            _ => "numbers",
        }
    }
}

#[cfg(sized)]
impl Named for Count {
    fn name(&self) -> String {
        String::new()
    }
}

#[cfg(inherited)]
mod inherited {
    trait Part<A>: Sized {}
    trait Whole<A> {}
    struct Local;
    impl<A, T: ?Sized + Part<A>> Whole<A> for T {}
    impl<A> Whole<A> for Local {}
}

#[cfg(item)]
mod item {
    trait Bytes {}
    impl<T: Iterator<Item = u8>> Bytes for T {}
    impl Bytes for std::vec::IntoIter<u32> {}
}

#[cfg(above)]
impl<A> Kind<A> for IntoIter<u32> {
    fn kind(self) -> &'static str {
        "numbers"
    }
}

fn main() {
    println!("{}, {}", 7u16.name(), "abc".name());
    let text = std::ptr::slice_from_raw_parts(&[2u32, 0] as *const [u32; 2], 4) as *const Text;
    println!("{}", unsafe { &*text }.name());
    println!("{}", Kind::<u8>::kind(Count(3)));
    println!("{}", Kind::<u8>::kind(vec!['a'].into_iter()));
}
