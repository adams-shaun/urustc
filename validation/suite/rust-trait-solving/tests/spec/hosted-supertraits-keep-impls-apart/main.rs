//! `impl<T, U: Render<T>> Draw<T> for U` beside `impl<T> Draw<T> for Paper`:
//! another crate may implement `Render<Theirs>` for `Paper`, but only if
//! `Paper` has the supertraits of `Render`, which this crate decides.

pub trait Surface {
    const SIDES: u32;
}

pub trait Render<T>: Surface {
    fn render(&self, ink: T) -> String;
}

pub trait Draw<T> {
    fn draw(&self, ink: T) -> String;
}

impl<T, U: Render<T>> Draw<T> for U {
    fn draw(&self, ink: T) -> String {
        format!("{} on {}", self.render(ink), U::SIDES)
    }
}

pub struct Paper;

#[cfg(not(any(blanket, open)))]
impl<T> Draw<T> for Paper {
    fn draw(&self, _: T) -> String {
        String::from("paper")
    }
}

/// Now a later crate could write `impl Render<Theirs> for Paper`.
#[cfg(held)]
impl Surface for Paper {
    const SIDES: u32 = 2;
}

/// `Copy` is a supertrait as well, and `Paper` has none.
pub trait Stamp<T>: Copy {
    fn stamp(self, with: T) -> u32;
}

pub trait Mark<T> {
    fn mark(self, with: T) -> u32;
}

impl<T, U: Stamp<T>> Mark<T> for U {
    fn mark(self, with: T) -> u32 {
        self.stamp(with) + self.stamp_again()
    }
}

trait Again: Copy {
    fn stamp_again(self) -> u32 {
        1
    }
}

impl<U: Copy> Again for U {}

impl<T> Mark<T> for Paper {
    fn mark(self, _: T) -> u32 {
        0
    }
}

/// `Vec<T>` is a `Surface`, so another crate may implement `Render` for it.
#[cfg(blanket)]
impl<T> Surface for Vec<T> {
    const SIDES: u32 = 0;
}

#[cfg(blanket)]
impl<T> Draw<T> for Vec<T> {
    fn draw(&self, _: T) -> String {
        String::new()
    }
}

/// core may give `String` a `Copy` one day.
#[cfg(open)]
impl<T> Mark<T> for String {
    fn mark(self, _: T) -> u32 {
        0
    }
}

struct Wall;

impl Surface for Wall {
    const SIDES: u32 = 1;
}

impl Render<&str> for Wall {
    fn render(&self, ink: &str) -> String {
        ink.to_uppercase()
    }
}

impl Stamp<u32> for u8 {
    fn stamp(self, with: u32) -> u32 {
        u32::from(self) * with
    }
}

fn main() {
    println!("{}", Wall.draw("red"));
    #[cfg(not(any(blanket, open)))]
    println!("{}", Paper.draw(4));
    println!("{} {}", 3u8.mark(5), Paper.mark("wax"));
}
