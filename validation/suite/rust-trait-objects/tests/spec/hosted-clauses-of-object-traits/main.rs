//! Two rules for a trait whose header bounds other types than `Self`. Naming
//! `dyn Log<Item = X>` does not require what the header says of `X`, but
//! calling one of the trait's methods does. And no supertrait or clause may
//! take `Self`, or a projection of it, as an argument: the object type could
//! not state it.

use std::fmt::Debug;

trait Source {
    type Item;
    fn item(&self) -> Self::Item;
}

/// `Item: Copy` is not `Self: Copy`, so there are objects of this trait.
trait Twice: Source<Item: Copy> {
    fn twice(&self) -> [Self::Item; 2] {
        let item = self.item();
        [item, item]
    }
}

trait Log<T>: Source
where
    Self::Item: Debug,
    T: Debug,
{
    fn log(&self, more: T) -> String {
        format!("{:?} {more:?}", self.item())
    }
}

/// What an associated type equals may name `Self`, and a clause on an
/// associated type of the trait's own may take projections: it is a bound of
/// that type.
trait Paired: Source + Pair<Both = (Self::Item, Self::Item)>
where
    Self::Other: From<Self::Item>,
{
    type Other;
    fn other(&self) -> (Self::Other, Self::Other) {
        let (first, second) = self.pair();
        (first.into(), second.into())
    }
}

trait Pair {
    type Both;
    fn pair(&self) -> Self::Both;
}

struct Count(u8);

impl Source for Count {
    type Item = u8;
    fn item(&self) -> u8 {
        self.0
    }
}
impl Twice for Count {}
impl<T: Debug> Log<T> for Count {}

impl Pair for Count {
    type Both = (u8, u8);
    fn pair(&self) -> (u8, u8) {
        (self.0, self.0 + 1)
    }
}
impl Paired for Count {
    type Other = u32;
}

struct Opaque;

/// Only the methods of `Log` need `Item: Debug`.
fn item(log: &dyn Log<Opaque, Item = Opaque>) -> Opaque {
    log.item()
}

fn generic<T: Copy>(source: &dyn Twice<Item = T>) -> [T; 2] {
    source.twice()
}

#[cfg(argument)]
fn argument(log: &dyn Log<Opaque, Item = u8>) -> String {
    log.log(Opaque)
}

#[cfg(constrained)]
fn constrained(source: &dyn Twice<Item = String>) -> [String; 2] {
    source.twice()
}

#[cfg(by_path)]
fn by_path(source: &dyn Twice<Item = String>) -> [String; 2] {
    Twice::twice(source)
}

#[cfg(marker)]
fn marker(source: &dyn Shared<Item = *const u8>) {
    source.share();
}
trait Shared: Source<Item: Send> {
    fn share(&self) {}
}
impl Shared for Count {}

#[cfg(callable)]
fn callable(_: &dyn Called<Item = u8>) {}
#[cfg(callable)]
trait Called: Source + Fn(Self::Item) {}

#[cfg(supertrait)]
fn supertrait(_: &dyn Compared<Item = u8>) {}
#[cfg(supertrait)]
trait Compared: Source + PartialEq<Self::Item> {}

#[cfg(clause)]
fn clause(_: &dyn Converted<Item = u8>) {}
#[cfg(clause)]
trait Converted: Source
where
    u32: From<Self::Item>,
{
}

#[cfg(receiver)]
fn receiver(_: &dyn Received<Item = u8>) {}
#[cfg(receiver)]
trait Received: Source
where
    String: PartialEq<Self>,
{
}

fn main() {
    let count = Count(4);
    let log: &dyn Log<&str, Item = u8> = &count;
    println!("{}", log.log("more"));
    let twice: &dyn Twice<Item = u8> = &count;
    println!("{:?} {:?}", generic(twice), Twice::twice(twice));
    (&count as &dyn Shared<Item = u8>).share();
    let paired: &dyn Paired<Item = u8, Both = (u8, u8), Other = u32> = &count;
    println!("{:?} {:?}", paired.other(), paired.pair());
    let _: fn(&dyn Log<Opaque, Item = Opaque>) -> Opaque = item;
}
