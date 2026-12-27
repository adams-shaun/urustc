//! A library that keeps callbacks of any type and gives them out by type.

use std::any::{Any, TypeId};

/// Gives back a part of what it is given.
pub type Part = for<'a> fn(&'a str) -> &'a str;
/// Gives back a name that it knows.
pub type Name = for<'a> fn(&'a str) -> &'static str;

/// Chooses the first of two.
pub type First = for<'a, 'b> fn(&'a str, &'b str) -> &'a str;
/// Chooses the second.
pub type Second = for<'a, 'b> fn(&'a str, &'b str) -> &'b str;

#[derive(Default)]
pub struct Callbacks(Vec<Box<dyn Any>>);

impl Callbacks {
    pub fn keep<T: 'static>(&mut self, callback: T) {
        self.0.push(Box::new(callback));
    }

    pub fn find<T: Copy + 'static>(&self) -> Option<T> {
        self.0.iter().find_map(|kept| kept.downcast_ref()).copied()
    }
}

/// The library's own callback, which borrows from its input.
pub fn standard() -> Callbacks {
    let mut callbacks = Callbacks::default();
    callbacks.keep::<Part>(|text| text.split(' ').next().unwrap_or(text));
    callbacks
}

/// The identities of these types, as this crate knows them.
pub fn identities() -> [TypeId; 6] {
    [
        TypeId::of::<Part>(),
        TypeId::of::<Name>(),
        TypeId::of::<First>(),
        TypeId::of::<Second>(),
        TypeId::of::<Box<dyn Fn(&str) -> &str>>(),
        TypeId::of::<Box<dyn Fn(&str) -> &'static str>>(),
    ]
}
