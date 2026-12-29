//! A `ref` binding borrows what its pattern matches. A constant that is
//! matched is promoted, as `&` promotes one, and the binding stays valid.

#[derive(Debug)]
struct Pair(u8, u32);

const fn last() -> &'static u32 {
    let [_, ref last] = [1, 2];
    last
}

const fn middle() -> &'static [Pair; 2] {
    let [_, ref middle @ .., _] = [Pair(1, 10), Pair(2, 20), Pair(3, 30), Pair(4, 40)];
    middle
}

fn matched(second: bool) -> &'static u32 {
    match (5, 6) {
        (_, ref number) if second => number,
        (ref number, _) => number,
    }
}

fn payload() -> &'static u32 {
    if let Some(ref number) = Some(3 + 4) {
        number
    } else {
        &0
    }
}

struct Sized<const N: usize>;
impl<const N: usize> Sized<N> {
    const ALL: [usize; 3] = [N, N + 1, N + 2];

    fn first() -> &'static usize {
        let [ref first, ..] = Self::ALL;
        first
    }
}

static LAST: &u32 = last();
const MIDDLE: &[Pair; 2] = middle();

#[cfg(MUTABLE)]
fn bad() -> &'static mut u32 {
    let ref mut number = 5;
    number
}
#[cfg(DROPPED)]
fn bad() -> &'static String {
    let ref text = String::new();
    text
}
#[cfg(PARTIAL)]
fn bad(second: u32) -> &'static u32 {
    let (ref first, _) = (5, second);
    first
}
#[cfg(CELL)]
fn bad() -> &'static std::cell::Cell<u32> {
    let ref cell = std::cell::Cell::new(5);
    cell
}

/// A value with a destructor is no constant to promote: it is dropped where the
/// statement ends, whatever borrowed it.
struct Loud(u8);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}
const HELD: (Loud, u8) = (Loud(9), 90);

fn dropped(second: bool) {
    match Loud(1) {
        ref loud => println!("matched {}", loud.0),
    }
    if let Some(ref loud) = Some(Loud(2))
        && second
    {
        println!("held {}", loud.0);
    } else {
        println!("passed");
    }
    let mut turn = 0;
    while let (ref loud, 3) = (Loud(3), 3 + turn) {
        println!("turn {}", loud.0);
        turn += 1;
    }
    match HELD.1 {
        ref number => println!("beside {number}"),
    }
    let ref loud = Loud(4);
    println!("kept {}", loud.0);
}

/// A value that holds none is one, though its type has a destructor.
fn nothing() -> (&'static Option<Loud>, &'static Option<Loud>) {
    let ref first = None;
    match None {
        ref second => (first, second),
    }
}

#[cfg(MATCHED)]
fn bad() -> &'static Loud {
    match Loud(1) {
        ref loud => loud,
    }
}
#[cfg(CONDITION)]
fn bad() -> &'static Loud {
    if let Some(ref loud) = Some(Loud(1)) { loud } else { loop {} }
}
#[cfg(LOOPED)]
fn bad() -> &'static Loud {
    while let ref loud = Loud(1) {
        return loud;
    }
    loop {}
}
#[cfg(BESIDE)]
fn bad() -> &'static u8 {
    match HELD {
        (_, ref number) => number,
    }
}
#[cfg(MATCHED_CELL)]
fn bad() -> &'static std::cell::Cell<u32> {
    match Some(const { std::cell::Cell::new(5) }) {
        Some(ref cell) => cell,
        None => loop {},
    }
}

/// Writes over what a finished call left on the stack.
#[inline(never)]
fn overwrite(with: u32) {
    std::hint::black_box([with; 400]);
}

fn main() {
    let found = (last(), matched(true), matched(false), payload());
    let (middle, first) = (middle(), (Sized::<4>::first(), Sized::<8>::first()));
    overwrite(99);
    println!("{found:?} {first:?}");
    println!("{middle:?}");
    println!("{LAST} {}", MIDDLE[1].0 as u32 + MIDDLE[0].1);
    let (first, second) = nothing();
    println!("{} {}", first.is_none(), second.is_none());
    dropped(false);
    dropped(true);
    // Each turn has its own storage for what is not promoted.
    for turn in 0..2 {
        let ref mut count = 5;
        *count += turn;
        println!("{count}");
    }
}
