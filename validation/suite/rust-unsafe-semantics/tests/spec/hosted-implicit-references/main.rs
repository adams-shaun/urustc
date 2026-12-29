//! What a raw pointer points to can be read in place. A method that takes a
//! reference to it needs more: the whole of it is valid, and nobody writes.
//! The compiler does not make such a reference where the reader sees none.

use std::mem::ManuallyDrop;

struct Page {
    lines: &'static [u8],
    title: Box<str>,
    sizes: [u8; 3],
}

macro_rules! at {
    ($pointer:expr) => {
        *$pointer
    };
}

fn read(page: *const Page, words: *const Vec<u8>, letters: *mut [u8]) -> usize {
    unsafe {
        // Said in the source.
        let mut sum = (&(*page).lines).len() + (&*letters).len();
        sum += (&mut *letters).get_mut(0).map_or(0, |first| {
            *first += 1;
            usize::from(*first)
        });
        // The length of an array is no part of what the pointer points to.
        sum += (*page).sizes.len() + usize::from((*page).sizes[1]);
        // The library does not mind for this one.
        sum += (*words).len();
        // The pointer has the length itself.
        sum += letters.len();
        #[allow(dangerous_implicit_autorefs)]
        {
            sum += (*page).title.len();
        }
        sum
    }
}

fn inner(value: *const ManuallyDrop<u8>) -> *const u8 {
    unsafe { &raw const *(&*value as &u8) }
}

#[cfg(text)]
fn text(at: *const str) -> bool {
    unsafe { (*at).is_empty() }
}

#[cfg(owned)]
fn owned(at: *const String) -> usize {
    unsafe { (*at).len() }
}

#[cfg(list)]
fn list(at: *const Vec<u8>) -> Option<&'static u8> {
    unsafe { (*at).get(0) }
}

#[cfg(field)]
fn field(at: *const Page) -> usize {
    unsafe { (*at).lines.len() }
}

#[cfg(boxed)]
fn boxed(at: *const Page) -> usize {
    unsafe { (*at).title.len() }
}

#[cfg(indexed)]
fn indexed(at: *const Page) -> usize {
    unsafe { (*at).lines[1..].len() }
}

#[cfg(trait_method)]
fn trait_method(at: *const [u8]) -> u8 {
    use std::ops::Index;
    unsafe { *(*at).index(0) }
}

#[cfg(unique)]
fn unique(at: *mut [u8]) {
    unsafe { *(*at).get_unchecked_mut(0) = 1 }
}

#[cfg(checked)]
fn checked(at: *mut Vec<u8>) -> bool {
    unsafe { (*at).get_mut::<usize>(0).is_some() }
}

#[cfg(through_deref)]
fn through_deref(at: *const ManuallyDrop<u8>) -> *const u8 {
    unsafe { &raw const **at }
}

#[cfg(in_a_macro)]
fn in_a_macro(at: *const [u8]) -> usize {
    unsafe { at!(at).len() }
}

#[cfg(sliced)]
fn sliced(at: *const Page) -> *const [u8] {
    unsafe { &raw const (*at).sizes[1..] }
}

fn main() {
    let page = Page {
        lines: b"abc",
        title: "page".into(),
        sizes: [1, 2, 3],
    };
    let mut letters = *b"01";
    println!("{}", read(&page, &vec![1, 2], &mut letters));
    println!("{}", unsafe { *at!(&&raw const letters) }[0]);
    println!("{}", unsafe { inner(&ManuallyDrop::new(7)).read() });
}
