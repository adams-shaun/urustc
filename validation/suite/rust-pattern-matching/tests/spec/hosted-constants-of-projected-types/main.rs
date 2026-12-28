// Constants whose declared types are associated types, as patterns.

use std::mem::size_of;

trait Tag {
    type Int;
}

struct Bytes<const N: usize>;

impl Tag for Bytes<1> {
    type Int = u8;
}

impl Tag for Bytes<2> {
    type Int = u16;
}

impl Tag for str {
    type Int = &'static str;
}

type TagOf<const N: usize> = <Bytes<N> as Tag>::Int;

#[allow(dead_code)]
#[repr(u8)]
enum Kind {
    Unit = 2,
    Bool,
    Text = 9,
}

type KindTag = TagOf<{ size_of::<Kind>() }>;
const UNIT: KindTag = Kind::Unit as KindTag;
const BOOL: KindTag = Kind::Bool as KindTag;
const TEXT: KindTag = Kind::Text as KindTag;

fn valid(tag: u8) -> bool {
    match tag {
        UNIT => true,
        BOOL | TEXT => true,
        _ => false,
    }
}

fn ranges(tag: KindTag, other: Option<KindTag>) -> u8 {
    match (tag, other) {
        (UNIT..=BOOL, None) => 1,
        (_, Some(TEXT..)) => 2,
        (..UNIT, Some(tag @ BOOL)) => tag,
        _ => 0,
    }
}

const WIDE: TagOf<{ size_of::<[Kind; 2]>() }> = 0x203;

fn wide(tag: u16) -> bool {
    matches!(tag, WIDE)
}

const HELLO: <str as Tag>::Int = "hello";

// The constant matches the reference itself.
fn greets(text: &str) -> bool {
    match text {
        HELLO => true,
        _ => false,
    }
}

fn first(texts: &[&str]) -> bool {
    matches!(texts, [HELLO, ..]) && matches!(&texts[0], &HELLO)
}

fn local(byte: u8) -> &'static str {
    const NEW_LINE: <Bytes<1> as Tag>::Int = b'\n';
    match byte {
        NEW_LINE => "line",
        _ => "other",
    }
}

#[cfg(wide)]
fn narrow(tag: u16) -> bool {
    matches!(tag, UNIT)
}

#[cfg(opaque)]
mod opaque {
    pub struct Plain(pub u8);
    impl super::Tag for Plain {
        type Int = Plain;
    }
    const PLAIN: <Plain as super::Tag>::Int = Plain(1);
    pub fn plain(value: Plain) -> bool {
        matches!(value, PLAIN)
    }
}

#[cfg(twice)]
fn nested(text: &&'static str) -> bool {
    matches!(text, HELLO)
}

fn main() {
    println!("{:?}", [1, 2, 3, 4, 9].map(valid));
    let pairs = [(3, None), (4, Some(9)), (1, Some(3)), (2, Some(3))];
    println!("{:?}", pairs.map(|(tag, other)| ranges(tag, other)));
    println!("{} {}", wide(0x203), wide(3));
    println!("{} {}", greets("hello"), greets("hell"));
    println!("{} {}", first(&["hello", "you"]), first(&["you"]));
    println!("{} {}", local(b'\n'), local(b'n'));
}
