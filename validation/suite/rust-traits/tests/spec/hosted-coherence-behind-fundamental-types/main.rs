// Another crate may implement `Local` for `Box<Theirs>`, as `Box` and `Pin`
// count as the type inside them. It may not implement a trait of `core` with
// arguments of its own choice for a type of ours.
use std::fmt::Debug;
use std::ops::Add;

pub trait Local {}

pub trait Name {
    fn name(&self) -> &'static str;
}

impl<T: Local> Name for T {
    fn name(&self) -> &'static str {
        "local"
    }
}

// Only this crate can implement `Local` for `Vec<_>`, and it does not.
impl<T> Name for Vec<Box<T>> {
    fn name(&self) -> &'static str {
        "vector of boxes"
    }
}

#[cfg(boxed)]
impl<T> Name for Box<T> {
    fn name(&self) -> &'static str {
        "box"
    }
}

#[cfg(pinned)]
impl<T> Name for std::pin::Pin<T> {
    fn name(&self) -> &'static str {
        "pin"
    }
}

pub struct Class;

#[cfg(own_box)]
impl Local for Box<Class> {}

impl Name for Box<Class> {
    fn name(&self) -> &'static str {
        "boxed class"
    }
}

impl Local for Class {}

pub trait Describe<X: ?Sized> {
    fn describe(&self) -> &'static str;
}

// The two impls meet only at `&Class`. The second needs `Class: Debug`, which
// only this crate could implement, as `Class` is its own.
impl<T: AsRef<Class>> Describe<Class> for T {
    fn describe(&self) -> &'static str {
        "as a class"
    }
}

#[cfg(not(same_argument))]
impl<T: AsRef<T> + Debug + ?Sized> Describe<T> for &T {
    fn describe(&self) -> &'static str {
        "as itself"
    }
}

#[cfg(same_argument)]
impl<T: Debug> Describe<Class> for &T {
    fn describe(&self) -> &'static str {
        "as itself"
    }
}

pub trait Sum<X> {
    fn sum(&self) -> &'static str;
}

impl<T: Add<Class>> Sum<Class> for T {
    fn sum(&self) -> &'static str {
        "adds a class"
    }
}

impl<T> Sum<T> for &T {
    fn sum(&self) -> &'static str {
        "a reference"
    }
}

struct Number;

impl Add<Class> for Number {
    type Output = ();
    fn add(self, _: Class) {}
}

impl AsRef<Class> for Class {
    fn as_ref(&self) -> &Class {
        self
    }
}

fn main() {
    println!("{}", Class.name());
    println!("{}", vec![Box::new(1)].name());
    println!("{}", Box::new(Class).name());
    println!("{}", Describe::<Class>::describe(&Class));
    #[cfg(not(same_argument))]
    println!("{}", Describe::<str>::describe(&"text"));
    println!("{} {}", Number.sum(), Sum::<u8>::sum(&&1u8));
}
