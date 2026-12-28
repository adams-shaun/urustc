//! Unit constructors as assignees, and constructors of enums whose other
//! variants have no values.

use std::convert::Infallible;
use std::marker::PhantomData;

struct Ready;

impl Drop for Ready {
    fn drop(&mut self) {
        println!("drop");
    }
}

struct Mark;

impl Mark {
    fn assign(self) {
        // The impl's `Self` is a value too.
        Self = self;
        Self = Mark;
        println!("marked");
    }
}

enum Only {
    Case,
}

impl Only {
    fn assign(self) {
        Self::Case = self;
    }
}

type Alias = Only;

#[allow(dead_code)]
enum Message<'a, T> {
    Never(Infallible, u8),
    Text(&'a str, T),
    Closed(T, Infallible),
}

#[allow(dead_code)]
enum Level {
    Low,
    High,
}

#[allow(dead_code)]
struct Tuple(u8);

#[allow(dead_code)]
const LIMIT: u32 = 3;

fn start(name: &str) -> Ready {
    println!("start {name}");
    Ready
}

fn parse(text: &str) -> Result<usize, Infallible> {
    Ok(text.len())
}

const fn counted(from: u8) -> u8 {
    let mut n = from;
    (n, Mark) = (n + 1, Mark);
    Only::Case = Only::Case;
    n
}

static COUNTED: u8 = counted(4);

fn main() {
    // The value is dropped, since no place takes it.
    Ready = start("one");
    let mut n = 0;
    (n, Ready) = (n + 1, start("two"));
    println!("{n} {COUNTED}");

    // A place keeps its value: the constructor reads nothing.
    let held = Ready;
    Ready = held;
    (Ready) = held;
    println!("held");
    drop(held);

    Mark.assign();
    Only::Case.assign();
    Alias::Case = Only::Case;
    <Only>::Case = Only::Case;
    [PhantomData, _] = [PhantomData::<u8>; 2];
    None = None::<Infallible>;

    let parts = (String::from("moved"), Mark);
    let mut assign = |value| (n, Only::Case) = value;
    assign((7, Only::Case));
    let take = || {
        Mark = parts.1;
        n
    };
    println!("{} {}", take(), parts.0);

    // The other variants cannot have a value.
    let (mut length, text, extra);
    Ok(length) = parse("four");
    println!("{length}");
    Ok(length) = parse("seven..");
    Message::Text(text, extra) = Message::Text("text", vec![length]);
    println!("{text} {extra:?}");

    #[cfg(CONSTANT)]
    {
        LIMIT = 3;
    }
    #[cfg(VARIANT)]
    {
        Level::Low = Level::Low;
    }
    #[cfg(NESTED)]
    {
        (n, Level::Low) = (1, Level::Low);
    }
    #[cfg(OPTION)]
    {
        Some(n) = Some(1);
    }
    #[cfg(TUPLE_PATH)]
    {
        Tuple = Tuple(1);
    }
    #[cfg(MISMATCH)]
    {
        Mark = Only::Case;
    }
}
