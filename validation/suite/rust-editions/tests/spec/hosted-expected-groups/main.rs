#![deny(warnings)]
//! An expected group holds if one of its lints reports something. A compiler
//! without all of them cannot say that it does not.

#[expect(unused)]
trait Shape {}

struct Square(u8);

impl Shape for Square {}

#[expect(unused)]
struct Size {
    #[expect(unused)]
    width: u8,
}

#[expect(nonstandard_style)]
fn Side(square: &Square) -> u8 {
    square.0
}

impl Square {
    #[expect(unused)]
    fn turn(&self) {}

    // Nothing polls the future with a location.
    #[expect(ungated_async_fn_track_caller)]
    #[track_caller]
    #[expect(unused, reason = "for later")]
    async fn draw(&self) {}

    #[cfg(no_op)]
    #[allow(unused)]
    #[track_caller]
    async fn erase(&self) {}
}

#[cfg(partly)]
#[expect(unknown_or_malformed_diagnostic_attributes)]
#[diagnostic::do_not_recommend]
impl Shape for u8 {}

fn main() {
    println!("{}", Side(&Square(4)));
}
