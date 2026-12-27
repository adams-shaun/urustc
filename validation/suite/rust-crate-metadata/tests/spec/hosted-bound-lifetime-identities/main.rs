//! Function pointers that differ in where a bound lifetime appears are
//! different types: a callback that borrows from its input must not be
//! taken for one whose result lives forever.

use callbacks::{Callbacks, First, Name, Part, Second, identities, standard};
use std::any::TypeId;

/// The same types, their lifetimes named and declared in another way.
fn respelled() -> [TypeId; 6] {
    [
        TypeId::of::<fn(&str) -> &str>(),
        TypeId::of::<fn(&str) -> &'static str>(),
        TypeId::of::<for<'y, 'x> fn(&'x str, &'y str) -> &'x str>(),
        TypeId::of::<for<'y, 'x> fn(&'x str, &'y str) -> &'y str>(),
        TypeId::of::<Box<dyn for<'x> Fn(&'x str) -> &'x str>>(),
        TypeId::of::<Box<dyn for<'x> Fn(&'x str) -> &'static str>>(),
    ]
}

fn main() {
    let kept = standard();
    let text = String::from("borrowed text");
    println!("{:?}", kept.find::<Part>().map(|part| part(&text)));
    println!("{:?}", kept.find::<Name>().map(|name| name(&text)));

    let mut chosen = Callbacks::default();
    chosen.keep::<Second>(|_, second| second);
    println!("{:?}", chosen.find::<First>().map(|f| f("one", "two")));
    chosen.keep::<First>(|first, _| first);
    println!("{:?}", chosen.find::<First>().map(|f| f("one", "two")));
    println!("{:?}", chosen.find::<Second>().map(|f| f("one", "two")));

    println!("{}", identities() == respelled());
    for (at, id) in identities().iter().enumerate() {
        let same = respelled().iter().filter(|&other| other == id).count();
        println!("{at}: {same}");
    }
}
