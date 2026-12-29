//! Each builtin attribute has the kinds of syntax it can stand on and the
//! input it takes. On another kind it is an error, not something to ignore.

#![recursion_limit = "200"]
// An empty list asks for nothing, so this is no unstable crate.
#![expect(unused_attributes)]
#![feature()]
#![cfg_attr(unknown, course)]

use std::fmt;

#[non_exhaustive]
pub struct Event {
    pub at: u32,
}

#[doc(alias = "log")]
pub trait Record {
    #[must_use]
    fn note(&self, #[allow(unused_variables)] at: u32) -> u32 {
        1
    }

    #[deprecated(since = "2.0", note = "use `note`")]
    fn write(&self) -> u32 {
        0
    }
}

#[automatically_derived]
impl fmt::Debug for Event {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at {}", self.at)
    }
}

impl Record for Event {}

/// A parameter of a function pointer can have the attributes of a parameter.
pub type Hook = fn(#[allow(unused)] at: u32, #[cfg(any())] more: u32) -> u32;

#[cold]
#[track_caller]
fn line() -> u32 {
    std::panic::Location::caller().line()
}

unsafe extern "C" {
    #[link_name = "abs"]
    safe fn magnitude(n: i32) -> i32;
}

#[cfg(parameter)]
fn refused(#[must_use] at: u32) -> u32 {
    at
}

#[cfg(pointer)]
type Refused = fn(#[inline] at: u32);

/// Those of a declaration's `...` are dropped with it, but for `cfg`.
#[rustfmt::skip]
type Tail = unsafe extern "C" fn(u32, #[inline] rest: ...) -> u32;
#[rustfmt::skip]
type NoTail = unsafe extern "C" fn(i32, #[cfg(any())] ...) -> i32;

#[cfg(comment)]
#[rustfmt::skip]
type Refused = unsafe extern "C" fn(u32, /** The rest. */ ...);

#[cfg(inner)]
fn refused() {
    #![no_link]
}

#[cfg(method)]
impl Event {
    #[used]
    fn refused(&self) {}
}

#[cfg(handler)]
#[panic_handler]
fn refused(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}

#[cfg(delimiters)]
#[doc[hidden]]
fn refused() {}

#[cfg(braces)]
#[derive{Clone}]
struct Refused;

#[cfg(alias)]
#[doc(alias = "event")]
impl Event {}

#[cfg(closure)]
fn refused() -> u32 {
    Some(1).map_or_else(
        #[track_caller]
        || 1,
        |n| n + 1,
    )
}

fn main() {
    let event = Event { at: 7 };
    let hook: Hook = |at| at + 1;
    println!("{event:?} {} {}", event.note(2), hook(8));
    println!("{} {}", line() > 0, magnitude(-3));
    unsafe extern "C" fn half(n: i32) -> i32 {
        n / 2
    }
    let half: NoTail = half;
    println!(
        "{} {}",
        unsafe { half(8) },
        size_of::<Tail>() == size_of::<usize>()
    );
}
