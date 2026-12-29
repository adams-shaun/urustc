//! `type_name` shows where a type binds a lifetime of its own: `for<'a>
//! fn(&'a u8)` and `fn(&'static u8)` are two types with two names.

use std::any::type_name;
use std::fmt::Debug;

struct Pair<'a, T>(#[allow(dead_code)] &'a T);

trait Visit<'a, T> {
    type Out;
}

fn name<T: ?Sized>() -> String {
    type_name::<T>().replace(concat!(module_path!(), "::"), "")
}

/// What a parameter stands for has no lifetime of the types around it.
fn around<T>() -> String {
    name::<fn(T, &T) -> T>()
}

fn main() {
    println!("{}", name::<fn(&u8) -> &u8>());
    println!("{}", name::<fn(&'static u8)>());
    println!(
        "{}",
        name::<for<'a> fn(Pair<'a, &'a u8>, (&'static u8,), [&'a mut u8; 2])>()
    );
    println!("{}", name::<for<'a> fn(&'a u8, fn(&'a u8, &u8))>());

    println!("{}", name::<dyn Fn(&u8) -> (u8,)>());
    println!(
        "{}",
        name::<dyn for<'a> Visit<'a, &'a u8, Out = (&'a u8, &'static u8)>>()
    );
    println!(
        "{}",
        name::<for<'a> fn(&'a (dyn Debug + Send + 'a), Box<dyn Debug>)>()
    );

    println!("{} {}", around::<&u8>(), around::<fn(&u8)>());
}
