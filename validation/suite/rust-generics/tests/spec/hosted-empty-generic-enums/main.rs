// A generic enum without variants has no fields to lay out in any of its
// instances. It names a type, or a case that never happens.
use std::marker::PhantomData;

trait Unit {
    const NAME: &'static str;

    fn scale() -> u32;
}

enum Power<const N: u32> {}

impl<const N: u32> Unit for Power<N> {
    const NAME: &'static str = "power";

    fn scale() -> u32 {
        10u32.pow(N)
    }
}

struct Length<U: Unit>(u32, PhantomData<U>);

impl<U: Unit> Length<U> {
    fn new(value: u32) -> Self {
        Length(value, PhantomData)
    }

    fn base(&self) -> u32 {
        self.0 * U::scale()
    }
}

enum Refused<const STRICT: bool> {}

struct Holds<const STRICT: bool> {
    problem: Option<Refused<STRICT>>,
    earlier: [Refused<STRICT>; 0],
    level: u8,
}

fn accept<const STRICT: bool>(level: Result<u8, Refused<STRICT>>) -> Holds<STRICT> {
    let Ok(level) = level;
    Holds {
        problem: None,
        earlier: [],
        level,
    }
}

fn main() {
    let (meters, kilometers) = (Length::<Power<0>>::new(7), Length::<Power<3>>::new(4));
    println!("{} {}", meters.base(), kilometers.base());
    println!("{} {}", <Power<3>>::NAME, size_of::<Holds<true>>());
    let held = accept::<true>(Ok(9));
    println!(
        "{} {}",
        held.level,
        held.problem.is_none() && held.earlier.is_empty()
    );
}
