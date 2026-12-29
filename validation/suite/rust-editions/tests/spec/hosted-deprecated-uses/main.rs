//! `deprecated` at each kind of use, and at none that only a derive makes.
#![deny(deprecated, unfulfilled_lint_expectations)]

use std::rc::Rc;

/// The derives name the variants and the fields; the program does not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub depth: u32,
    #[deprecated(note = "count from `depth`")]
    pub level: u32,
}

#[deprecated]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mode {
    Fast,
    Exact { digits: u8 },
}

#[derive(Default)]
pub struct Pair(pub u32, #[deprecated] pub u32);

#[deprecated]
pub trait Legacy {
    type Output;
    fn run(&self) -> u32;
}

/// An implementation repeats the names that its trait gives.
#[expect(deprecated)]
impl Legacy for Pair {
    type Output = u32;
    fn run(&self) -> u32 {
        self.0
    }
}

#[deprecated]
pub mod old {
    pub struct Token;

    /// One deprecation covers the module and its own uses of its items.
    pub fn token() -> Token {
        Token
    }
}

/// Each expectation holds because of one use.
fn expected(settings: &mut Settings, pair: Rc<Pair>) -> u32 {
    #[expect(deprecated)]
    let Settings { level, .. } = *settings;
    #[expect(deprecated)]
    let Pair(_, second) = *pair;
    #[expect(deprecated)]
    let third = pair.1;
    #[expect(deprecated)]
    {
        (settings.level, _) = (4, 5);
    }
    #[expect(deprecated)]
    let other = Settings {
        level: 6,
        ..Settings::default()
    };
    #[expect(deprecated)]
    let run = pair.run();
    level + second + third + run + other.depth
}

#[expect(deprecated)]
fn digits(mode: Mode) -> u8 {
    match mode {
        Mode::Fast => 0,
        Mode::Exact { digits } => digits,
    }
}

#[cfg(pattern)]
pub fn pattern(settings: Settings) -> u32 {
    let Settings { level, .. } = settings;
    level
}

#[cfg(literal)]
pub fn literal() -> Settings {
    Settings { depth: 1, level: 2 }
}

#[cfg(field)]
pub fn field(pair: Rc<Pair>) -> u32 {
    pair.1
}

#[cfg(assignee)]
pub fn assignee(settings: &mut Settings) {
    (settings.level, _) = (1, 2);
}

#[cfg(named)]
pub fn named(_: Option<Mode>) {}

#[cfg(projection)]
#[allow(clippy::all)]
pub type Projection = <Pair as Legacy>::Output;

#[cfg(glob)]
pub use old::*;

fn main() {
    let mut settings = Settings::default();
    println!("{}", expected(&mut settings, Rc::new(Pair(1, 2))));
    #[expect(deprecated)]
    let exact = Mode::Exact { digits: 7 };
    println!("{settings:?} {}", digits(exact));
    // The elements of a tuple are no fields of `Pair`.
    let plain = (1, 2);
    println!("{}", plain.0 + plain.1);
}
