//! `&u32` as the result of a method has the lifetime of the reference to
//! `Self` in the receiver, if the receiver's type is written with one. Else the
//! other parameters say it, as in a function.

use std::pin::Pin;
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Held<'a> {
    value: &'a u32,
}

type Same<'a> = Held<'a>;

impl<'a> Held<'a> {
    /// `'a` belongs to no reference to `Held`.
    fn pass(self: Held<'a>, other: &u32) -> &u32 {
        println!("passing {}", self.value);
        other
    }

    fn unbox(self: Box<Held<'a>>, other: &u32) -> &u32 {
        println!("unboxed {}", self.value);
        other
    }

    /// The name of the struct is as good as `Self`.
    fn own(self: &Held<'a>, other: &u32) -> &u32 {
        println!("beside {other}");
        self.value
    }

    /// So is what holds it.
    fn shared(self: &Rc<Self>, other: &u32) -> &u32 {
        println!("beside {other}");
        self.value
    }

    fn pinned(self: Pin<&mut Self>, other: &u32) -> &u32 {
        println!("beside {other}");
        self.get_mut().value
    }

    /// An alias is another name, so nothing here is known to be `Self`.
    fn aliased<'b>(self: &Same<'a>, other: &'b u32) -> &'b u32 {
        println!("aliased {}", self.value);
        other
    }

    #[cfg(alias)]
    fn wrong(self: &Same<'a>) -> &u32 {
        self.value
    }

    #[cfg(boxed)]
    fn wrong(self: Box<Held<'a>>) -> &u32 {
        self.value
    }

    #[cfg(other)]
    fn wrong(self: &Rc<Self>, other: &u32) -> &u32 {
        other
    }

    #[cfg(several)]
    fn wrong(self: Rc<Held<'a>>, one: &u32, two: &u32) -> &u32 {
        if *one > 1 { one } else { two }
    }
}

fn main() {
    let value = 1;
    let mut held = Held { value: &value };
    println!("{}", held.pass(&2));
    println!("{}", Box::new(held).unbox(&3));
    println!("{}", held.own(&4));
    println!("{}", Rc::new(held).shared(&5));
    println!("{}", Pin::new(&mut held).pinned(&6));
    println!("{}", held.aliased(&7));
}
