// A type may nest as deep as the crate's `recursion_limit` lets it. One that
// grows without an end is refused at any limit.
#![recursion_limit = "1024"]

use std::marker::PhantomData;

#[derive(Default)]
struct Link<T> {
    here: u8,
    rest: T,
}

type By4<T> = Link<Link<Link<Link<T>>>>;
type By16<T> = By4<By4<By4<By4<T>>>>;
type By64<T> = By16<By16<By16<By16<T>>>>;
// 320 links.
type Chain = By64<By64<By64<By64<By64<()>>>>>;

trait Sum {
    const LINKS: usize;
    fn number(&mut self, next: u8);
    fn sum(&self) -> u32;
}

impl Sum for () {
    const LINKS: usize = 0;
    fn number(&mut self, _: u8) {}
    fn sum(&self) -> u32 {
        0
    }
}

impl<T: Sum> Sum for Link<T> {
    const LINKS: usize = 1 + T::LINKS;
    fn number(&mut self, next: u8) {
        self.here = next;
        self.rest.number(next.wrapping_add(1));
    }
    fn sum(&self) -> u32 {
        u32::from(self.here) + self.rest.sum()
    }
}

// Named, but not stored.
struct Named<T>(PhantomData<T>, u16);

#[cfg(grows)]
mod growing {
    pub trait Next {
        type Out;
    }
    impl<T> Next for T {
        type Out = Option<Cycle<(T, T)>>;
    }
    pub struct Cycle<T: Next> {
        pub next: T::Out,
    }
    pub const SIZE: usize = size_of::<Cycle<u8>>();
}

#[cfg(grows)]
const _: usize = growing::SIZE;

fn main() {
    let mut chain = Chain::default();
    chain.number(0);
    println!("{} {}", Chain::LINKS, chain.sum());
    println!("{} {}", size_of_val(&chain), size_of::<Option<Chain>>());
    let named = Named::<Chain>(PhantomData, 7);
    println!("{} {}", size_of_val(&named), named.1);
}
