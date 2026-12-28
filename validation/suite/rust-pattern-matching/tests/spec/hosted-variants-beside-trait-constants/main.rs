//! A path through an enum's type names its variant before an associated
//! constant of the same name. The pattern then looks through a reference, as
//! every variant's does, whatever the type of that constant is.

trait Limits {
    const MAX: &'static str;
    const MIN: u8;
    const FEW: u8;
}

#[derive(Clone, Copy)]
enum Level {
    MAX,
    MIN(u8),
    At(u8),
}

impl Limits for Level {
    const MAX: &'static str = "most";
    const MIN: u8 = 1;
    const FEW: u8 = 3;
}

type Named = Level;
type Again = Named;

impl Level {
    fn own(&self) -> &'static str {
        match self {
            Self::MAX => "MAX",
            Self::MIN(<Self as Limits>::MIN) => "MIN, the constant's",
            Self::MIN(_) => "MIN",
            Self::At(Self::FEW) => "few",
            Self::At(_) => "at",
        }
    }
}

fn named(level: &&Level) -> &'static str {
    match level {
        <Again>::MAX => "MAX",
        Named::MIN(1..=Level::FEW) => "MIN, small",
        Again::MIN(_) => "MIN",
        Level::At(_) => "at",
    }
}

#[derive(Debug)]
enum Slot<T> {
    MAX,
    Used(T),
}

impl<T> Limits for Slot<T> {
    const MAX: &'static str = "slot";
    const MIN: u8 = 0;
    const FEW: u8 = 0;
}

type Bytes = Slot<u8>;

impl<T> Slot<T> {
    fn free(&mut self) -> bool {
        matches!(self, Self::MAX)
    }
}

fn free(slots: &[Bytes]) -> usize {
    let free = |slot: &&Bytes| matches!(slot, <Slot<u8>>::MAX | Bytes::Used(0));
    slots.iter().filter(free).count()
}

/// The constant itself needs the trait's name here, and matches a text.
fn text(text: &str) -> bool {
    match text {
        <Level as Limits>::MAX => true,
        _ => false,
    }
}

/// A type without such a variant has the constant.
struct Plain;

impl Limits for Plain {
    const MAX: &'static str = "plain";
    const MIN: u8 = 0;
    const FEW: u8 = 0;
}

impl Plain {
    fn is(text: &str) -> bool {
        matches!(text, Self::MAX)
    }
}

fn main() {
    let levels = [
        Level::MAX,
        Level::MIN(1),
        Level::MIN(9),
        Level::At(3),
        Level::At(4),
    ];
    for level in &levels {
        println!("{} / {}", level.own(), named(&level));
    }
    let slots = [Slot::MAX, Slot::Used(0), Slot::Used(1)];
    println!("{} {}", free(&slots), Slot::Used("a").free());
    println!("{:?}", slots[2]);
    println!("{} {}", text("most"), text("MAX"));
    println!("{} {}", Plain::is("plain"), Plain::is("most"));

    #[cfg(constant)]
    match &levels[0] {
        <Level as Limits>::MAX => {}
        _ => {}
    }
    #[cfg(compared)]
    match "most" {
        Level::MAX => {}
        _ => {}
    }
}
