// A borrow of another crate's constant lives forever when its value needs no
// drop and has no cell, as one of the crate's own constants does.
use settings::{Method, Name};
use std::cell::Cell;

fn none() -> &'static Name {
    &settings::NONE
}

fn get() -> &'static str {
    settings::GET.name()
}

fn cell() -> &'static Option<Cell<u8>> {
    #[cfg(not(with_drop))]
    {
        &settings::EMPTY
    }
    #[cfg(with_drop)]
    {
        &settings::FULL
    }
}

fn main() {
    println!("{} {}", none().1, none().0.is_none());
    println!("{} {}", get(), cell().is_none());
    let _: fn(&'static Method) -> &'static str = Method::name;
}
