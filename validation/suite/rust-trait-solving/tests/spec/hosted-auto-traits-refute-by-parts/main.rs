//! Two impls overlap although one asks for an auto trait, unless a part of
//! the type can never have it.
#![feature(auto_traits, negative_impls)]

use std::fmt::Debug;

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Send + Debug + ?Sized> Describe for T {
    fn describe(&self) -> String {
        format!("sent {self:?}")
    }
}

/// Never `Send`: the crate says so itself.
struct Token;

impl !Send for Token {}

/// Neither is what holds one,
struct Holder {
    _token: Token,
    id: u32,
}

impl Describe for Holder {
    fn describe(&self) -> String {
        format!("holder {}", self.id)
    }
}

/// or an object that does not name the trait.
trait Shape {
    fn sides(&self) -> u32;
}

struct Square;

impl Shape for Square {
    fn sides(&self) -> u32 {
        4
    }
}

impl Describe for dyn Shape {
    fn describe(&self) -> String {
        format!("shape of {} sides", self.sides())
    }
}

struct Borrowed<'a>(&'a dyn Shape);

impl Describe for Borrowed<'_> {
    fn describe(&self) -> String {
        format!("borrowed {}", self.0.sides())
    }
}

/// A crate's own auto trait: nobody else can implement it.
auto trait Plain {}

impl !Plain for *const u8 {}

trait Count {
    fn count(&self) -> u32;
}

impl<T: Plain> Count for T {
    fn count(&self) -> u32 {
        1
    }
}

struct Raw(#[allow(dead_code)] *const u8, u32);

impl Count for Raw {
    fn count(&self) -> u32 {
        self.1
    }
}

trait Marked {}

impl<T: Send> Marked for T {}

#[cfg(no_parts)]
impl Marked for Square {}

/// Another version of the library could make a pointer `Send`.
struct Pointer(#[allow(dead_code)] *const u8);

#[cfg(unknown_part)]
impl Marked for Pointer {}

struct Wrapper<T>(T);

#[cfg(generic_part)]
impl<T> Marked for Wrapper<T> {}

trait Linked {
    type Next;
}

#[cfg(met_again)]
impl<T: Send> Linked for T {
    type Next = u8;
}

impl Linked for Node {
    type Next = u8;
}

struct Node(Box<<Node as Linked>::Next>);

#[cfg(by_reference)]
impl Marked for &Square {}

impl<T: Send> Wrapper<T> {
    fn sent(&self) -> &T {
        &self.0
    }
}

#[cfg(inherent)]
impl Wrapper<Pointer> {
    fn sent(&self) -> u8 {
        0
    }
}

fn marked<T: Marked>(_: T) -> &'static str {
    "marked"
}

fn main() {
    println!("{}", 5.describe());
    println!(
        "{}",
        Holder {
            _token: Token,
            id: 7
        }
        .describe()
    );
    println!("{}", (&Square as &dyn Shape).describe());
    println!("{}", Borrowed(&Square).describe());
    println!("{} {}", 'x'.count(), Raw(std::ptr::null(), 3).count());
    println!("{} {}", marked(Square), Wrapper(8).sent());
    println!(
        "{} {}",
        Node(Box::new(2)).0,
        Pointer(std::ptr::null()).0.is_null()
    );
}
