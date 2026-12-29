#![deny(warnings)]
//! `#[macro_use(..)]` takes the macros it names from the root of the crate,
//! and all of them must be there.

#[macro_use(two)]
#[macro_use(second, three, assert_two)]
extern crate tools;

// Without a list it takes them all.
#[cfg(repeated)]
#[macro_use]
#[macro_use(three)]
extern crate tools as again;

#[cfg(absent)]
#[macro_use(four)]
extern crate tools as absent;

#[cfg(not_exported)]
#[macro_use(private)]
extern crate tools as not_exported;

#[cfg(in_module)]
#[macro_use(inner)]
extern crate tools as in_module;

#[cfg(function)]
#[macro_use(two, value)]
extern crate tools as function;

#[cfg(inert)]
#[macro_use(inline)]
extern crate std as inert;

#[cfg(renamed)]
#[macro_use(three, one_more)]
extern crate tools as renamed;

fn main() {
    assert_two!(two!());
    println!("{} {} {}", two!(), second!(), three!());
}
