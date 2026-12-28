//! Constants that turn a struct around a pointer to a sized value into one
//! around a pointer to a slice or a trait object.
use std::pin::Pin;
use std::ptr::NonNull;

pub const fn dangling_slice<T>() -> NonNull<[T]> {
    NonNull::<[T; 2]>::dangling()
}

trait Name {
    fn name(&self) -> String;
}

trait Loud: Name {
    fn shout(&self) -> String {
        self.name().to_uppercase()
    }
}

impl Name for u16 {
    fn name(&self) -> String {
        format!("number {self}")
    }
}

impl Loud for u16 {}

static NUMBER: u16 = 6;
static WORDS: [u16; 3] = [4, 5, 6];

const SLICE: NonNull<[i32]> = dangling_slice();
const LISTED: [NonNull<[u16]>; 2] = [
    NonNull::from_ref(&WORDS),
    NonNull::<[u16; 5]>::dangling() as NonNull<[u16]>,
];
const PINNED: Pin<&'static dyn Name> = {
    let number: Pin<&'static u16> = Pin::static_ref(&NUMBER);
    number
};
const LOUD: NonNull<dyn Loud> = NonNull::from_ref(&NUMBER);
const UPCAST: NonNull<dyn Name> = LOUD;

fn main() {
    println!(
        "{} {}",
        SLICE.len(),
        SLICE.cast::<i32>() == NonNull::dangling()
    );
    println!("{:?} {}", unsafe { LISTED[0].as_ref() }, LISTED[1].len());
    println!("{}", PINNED.name());
    println!("{}", unsafe { LOUD.as_ref() }.shout());
    println!("{}", unsafe { UPCAST.as_ref() }.name());
}
