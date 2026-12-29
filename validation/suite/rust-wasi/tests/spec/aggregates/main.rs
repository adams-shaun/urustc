//! Small aggregates cross calls whole, whatever their size is in words of 32 bits: one to
//! four words, and sizes between. Their bytes arrive in order through a direct call, a
//! pointer to a function, a closure and a method of a trait object, as an argument and as a
//! result, and a caller's own value stays what it was.

use std::hint::black_box;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Three(u8, u8, u8);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Six(u16, u16, u16);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Words2(u32, i32);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Words3(u32, i32, u32);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Words4(u32, i32, u32, f32);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mixed(u8, u32);

/// Changes its own copy of each argument and gives it back.
trait Step: Copy {
    fn step(self) -> Self;
}
impl Step for Three {
    fn step(self) -> Self { Three(self.1, self.2, self.0.wrapping_add(1)) }
}
impl Step for Six {
    fn step(self) -> Self { Six(self.1, self.2, self.0.wrapping_add(1)) }
}
impl Step for Words2 {
    fn step(self) -> Self { Words2(self.1 as u32, self.0.wrapping_add(1) as i32) }
}
impl Step for Words3 {
    fn step(self) -> Self { Words3(self.2, self.0 as i32, self.1.wrapping_sub(1) as u32) }
}
impl Step for Words4 {
    fn step(self) -> Self { Words4(self.2, self.0 as i32, self.1 as u32, self.3 * 2.0) }
}
impl Step for Mixed {
    fn step(self) -> Self { Mixed(self.1 as u8, u32::from(self.0) << 24 | self.1 >> 8) }
}
impl Step for &str {
    fn step(self) -> Self { &self[1..] }
}
impl Step for Option<u32> {
    fn step(self) -> Self { self.and_then(|x| x.checked_sub(3)) }
}
impl Step for u64 {
    fn step(self) -> Self { self.rotate_left(20) }
}

#[inline(never)]
fn direct<T: Step>(before: u64, value: T, after: u32) -> (T, u64) {
    (value.step(), before + u64::from(after))
}

trait Taker<T> {
    fn take(&mut self, value: T, times: u8) -> T;
}
struct Counter(u32);
impl<T: Step> Taker<T> for Counter {
    #[inline(never)]
    fn take(&mut self, mut value: T, times: u8) -> T {
        for _ in 0..times {
            value = value.step();
            self.0 += 1;
        }
        value
    }
}

#[inline(never)]
fn through<T: Step + std::fmt::Debug + PartialEq>(value: T) {
    let called: fn(u64, T, u32) -> (T, u64) = black_box(direct::<T>);
    let (once, sum) = called(1 << 33, value, u32::MAX);
    let mut seen = 0;
    let mut closure = |given: T, extra: u32| {
        seen += extra;
        given.step().step()
    };
    let twice = { let f: &mut dyn FnMut(T, u32) -> T = black_box(&mut closure); f(value, 9) };
    let mut counter = Counter(0);
    let taker: &mut dyn Taker<T> = black_box(&mut counter);
    let thrice = taker.take(value, 3);
    assert_eq!(once.step(), twice);
    assert_eq!(twice.step(), thrice);
    println!("{value:?} {once:?} {twice:?} {thrice:?} {sum} {seen} {}", counter.0);
}

/// More arguments than words of one, so that a wide one lies between others.
#[inline(never)]
fn many(a: &str, b: u8, c: Words2, d: &[u16], e: u64, f: Words3, g: Option<u8>) -> String {
    format!("{a} {b} {c:?} {d:?} {e} {f:?} {g:?}")
}

/// The LowIR states which `i64` is two words, in a definition and in a call through a pointer.
#[unsafe(no_mangle)]
#[inline(never)]
fn whole_and_words(number: u64, words: &[u8]) -> u64 {
    number + words.len() as u64
}

#[unsafe(no_mangle)]
#[inline(never)]
fn through_pointer(call: fn(u64, &[u8]) -> u64, words: &[u8]) -> u64 {
    call(1 << 40, words)
}

fn main() {
    assert_eq!(through_pointer(whole_and_words, b"words"), (1 << 40) + 5);
    through(black_box(Three(1, 2, 255)));
    through(black_box(Six(1, 65535, 3)));
    through(black_box(Words2(u32::MAX, -2)));
    through(black_box(Words3(1, -2, 0x8000_0000)));
    through(black_box(Words4(1, -2, 3, 0.5)));
    through(black_box(Mixed(255, 0x0102_0304)));
    through(black_box("words"));
    through(black_box(Some(8)));
    through(black_box(0xfedc_ba98_7654_3210u64));
    let numbers = black_box([3u16, 4, 5]);
    println!("{}", many("first", 7, Words2(8, -9), &numbers[1..], 1 << 40, Words3(1, 2, 3), Some(0)));
}
