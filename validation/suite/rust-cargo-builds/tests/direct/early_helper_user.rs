//! Helper attributes before their derive: only the crate can allow them.
#![deny(warnings)]
#![cfg_attr(not(denied), allow(legacy_derive_helpers))]
#![allow(dead_code)]

use early_helper::Notes;

#[note]
#[derive(Clone, Notes)]
#[note]
struct Around {
    #[note]
    field: u8,
}

#[note(first)]
#[derive(Clone)]
#[aside = "second"]
#[derive(Notes)]
struct Later;

#[cfg(no_derive)]
#[note]
struct Without;

macro_rules! declare {
    ($name:ident) => {
        #[note]
        #[derive(Notes)]
        struct $name;
    };
}

// What a macro made has the levels around its call.
#[allow(legacy_derive_helpers)]
mod inside {
    use early_helper::Notes;

    declare!(Made);

    pub fn notes() -> usize {
        Made::NOTES
    }
}

fn main() {
    assert_eq!((Around::NOTES, Later::NOTES, inside::notes()), (3, 1, 1));
}
