// What a procedure states of integers that have bit patterns without a
// meaning (src/lower/facts.rs), beside types that allow every pattern, or of
// which the lowest patterns are the ones without a meaning.
use std::hint::black_box;
use std::mem::MaybeUninit;
use std::num::NonZeroU8;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Field,
    Element,
    Deref,
}

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
enum Sparse {
    Two = 2,
    Five = 5,
    Nine = 9,
}

#[derive(Clone, Copy, Debug)]
#[repr(i8)]
enum Signed {
    Down = -1,
    Up = 1,
}

struct Switch {
    turns: u32,
    on: bool,
}

#[derive(Clone, Copy, Debug)]
enum State {
    Flag(bool),
    Level(u8),
    Unknown,
}

/// The tag stands before the fields.
#[derive(Clone, Copy, Debug)]
enum Step {
    Field(u32),
    Elements(u64, u64),
    Deref,
    Slice([u32; 5]),
}

#[derive(Clone, Copy)]
struct Marked {
    count: u32,
    mark: Option<bool>,
}

#[unsafe(no_mangle)]
#[inline(never)]
fn kind_of(kind: &Kind) -> Kind {
    *kind
}
#[unsafe(no_mangle)]
#[inline(never)]
fn given_kind(kind: Kind, flag: bool, letter: char) -> u32 {
    kind as u32 + u32::from(flag) + letter as u32
}
#[unsafe(no_mangle)]
#[inline(never)]
fn given_sparse(value: Sparse) -> u32 {
    value as u32
}
#[unsafe(no_mangle)]
#[inline(never)]
fn letter_of(letter: &char) -> u32 {
    *letter as u32
}
#[unsafe(no_mangle)]
#[inline(never)]
fn mark_of(marked: &Marked) -> Option<bool> {
    marked.mark
}
#[unsafe(no_mangle)]
#[inline(never)]
fn length(step: &Step) -> u64 {
    match step {
        Step::Field(at) => u64::from(*at),
        Step::Elements(from, to) => to - from,
        Step::Deref => 0,
        Step::Slice(parts) => parts.len() as u64,
    }
}

/// The tag that decides is the one in the copy.
#[unsafe(no_mangle)]
#[inline(never)]
fn length_of_copy(steps: &[Step], at: usize) -> u64 {
    let step = steps[at];
    match step {
        Step::Field(at) => u64::from(at),
        Step::Elements(from, to) => to - from,
        Step::Deref => 0,
        Step::Slice(parts) => u64::from(parts[4]),
    }
}
#[unsafe(no_mangle)]
#[inline(never)]
fn any_byte(byte: &u8) -> u32 {
    u32::from(*byte)
}
#[unsafe(no_mangle)]
#[inline(never)]
fn given_others(byte: u8, some: NonZeroU8, sign: Signed) -> i32 {
    i32::from(byte) + i32::from(some.get()) + sign as i32
}
/// The place may hold no `Kind` yet.
#[unsafe(no_mangle)]
#[inline(never)]
fn copied(place: &MaybeUninit<Kind>) -> MaybeUninit<Kind> {
    *place
}
/// A truth value is a byte below 2.
#[unsafe(no_mangle)]
#[inline(never)]
fn is_set(switch: &Switch) -> bool {
    switch.on
}
#[unsafe(no_mangle)]
#[inline(never)]
fn turn(switch: &mut Switch) {
    switch.on = !switch.on;
}
/// The byte of the flag is that of the level in another variant.
#[unsafe(no_mangle)]
#[inline(never)]
fn copied_state(state: &State) -> State {
    *state
}
#[unsafe(no_mangle)]
#[inline(never)]
fn level_of(state: &State) -> u32 {
    match *state {
        State::Flag(flag) => u32::from(flag),
        State::Level(level) => u32::from(level),
        State::Unknown => 300,
    }
}
#[unsafe(no_mangle)]
#[inline(never)]
fn copied_flag(place: &MaybeUninit<bool>) -> MaybeUninit<bool> {
    *place
}

fn main() {
    for kind in black_box([Kind::Field, Kind::Element, Kind::Deref]) {
        println!("{:?} {}", kind_of(&kind), given_kind(kind, kind == Kind::Deref, 'a'));
    }
    println!("{}", given_kind(black_box(Kind::Deref), true, char::MAX));
    for value in black_box([Sparse::Two, Sparse::Five, Sparse::Nine]) {
        println!("{value:?} {}", given_sparse(value));
    }
    println!("{} {}", letter_of(&black_box('é')), letter_of(&black_box(char::MAX)));
    for mark in black_box([None, Some(false), Some(true)]) {
        let marked = black_box(Marked { count: 7, mark });
        println!("{:?} {}", mark_of(&marked), marked.count);
    }
    let steps = [
        Step::Field(3),
        Step::Elements(2, 9),
        Step::Deref,
        Step::Slice([1, 2, 3, 4, 5]),
    ];
    for step in black_box(&steps) {
        println!("{step:?} {}", length(step));
    }
    for at in 0..steps.len() {
        print!("{} ", length_of_copy(black_box(&steps), at));
    }
    println!();
    println!("{}", any_byte(&black_box(255)));
    let most = NonZeroU8::MAX;
    println!("{}", given_others(black_box(255), black_box(most), black_box(Signed::Down)));
    println!("{}", given_others(0, NonZeroU8::MIN, black_box(Signed::Up)));
    // A pattern that no `Kind` has goes through the place unchanged.
    let place: MaybeUninit<Kind> = MaybeUninit::uninit();
    let mut place = black_box(place);
    unsafe { place.as_mut_ptr().cast::<u8>().write(200) };
    let copy = copied(&place);
    println!("{}", unsafe { copy.as_ptr().cast::<u8>().read() });
    let mut switch = black_box(Switch { turns: 5, on: false });
    turn(&mut switch);
    print!("{} ", is_set(&switch));
    turn(&mut switch);
    println!("{} {}", is_set(&switch), switch.turns);
    for state in black_box([State::Flag(true), State::Level(200), State::Unknown]) {
        print!("{:?} {} ", copied_state(&state), level_of(&state));
    }
    println!();
    let place: MaybeUninit<bool> = MaybeUninit::uninit();
    let mut place = black_box(place);
    unsafe { place.as_mut_ptr().cast::<u8>().write(77) };
    let copy = copied_flag(&place);
    println!("{}", unsafe { copy.as_ptr().cast::<u8>().read() });
}
