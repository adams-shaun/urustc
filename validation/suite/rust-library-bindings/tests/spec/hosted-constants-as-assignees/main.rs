//! A path that starts at a type and names its constant is a pattern on the
//! left of an assignment, as a unit struct is: nothing is stored, and no
//! other value may be one of the type. A field of a constant is a place of a
//! temporary.
#![allow(const_item_mutation, dead_code)]

#[derive(Debug, PartialEq, Eq)]
struct Token;

impl Token {
    const ONLY: Token = Token;
    const PAIR: ([Token; 2], ()) = ([Token, Token], ());
}

impl Drop for Token {
    fn drop(&mut self) {
        println!("drop");
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Mode {
    On,
    Off,
}

struct Unit<T>(T);

impl<T> Unit<T> {
    const NONE: () = ();
    const NUMBER: u8 = 5;
    const MODE: Mode = Mode::On;
    const EMPTY: &'static str = "";
    const ARRAY: [u8; 2] = [1, 2];
    const SHARED: &'static u8 = &1;

    fn new() {}

    fn inside() -> u8 {
        let number;
        (Self::NONE, number) = ((), 1);
        number
    }
}

trait Zero {
    const ZERO: ();
}

impl Zero for u8 {
    const ZERO: () = ();
}

const FREE: () = ();
const FIVE: u8 = {
    let five;
    (Unit::<u8>::NONE, five) = ((), 5);
    five
};

#[cfg(GENERIC)]
fn generic<T: Zero>() {
    (T::ZERO, _) = ((), 1);
}

fn main() {
    let count;
    (Token::ONLY, count) = (Token, 1);
    println!("one {count}");
    Token::PAIR = ([Token, Token], ());
    println!("two");
    [<Token>::ONLY, ..] = [Token];
    println!("{} {FIVE}", Unit::<u8>::inside());

    Unit::<u8>::ARRAY[0] = 7;
    (Unit::<u8>::ARRAY[1], _) = (7, 8);
    println!("{:?}", Unit::<u8>::ARRAY);

    #[cfg(NUMBER)]
    (Unit::<u8>::NUMBER = 5);
    #[cfg(PART)]
    ((Unit::<u8>::NUMBER, _) = (5, 6));
    #[cfg(VARIANT)]
    ([Unit::<u8>::MODE] = [Mode::On]);
    #[cfg(FREE)]
    ((FREE, _) = ((), 1));
    #[cfg(TRAIT)]
    ((<u8 as Zero>::ZERO, _) = ((), 1));
    #[cfg(TEXT)]
    (Unit::<u8>::EMPTY = "");
    #[cfg(COMPOUND)]
    (Unit::<u8>::NUMBER += 1);
    #[cfg(FUNCTION)]
    ((Unit::<u8>::new, _) = ((), 1));
    #[cfg(REFERENT)]
    (*Unit::<u8>::SHARED = 1);
}
