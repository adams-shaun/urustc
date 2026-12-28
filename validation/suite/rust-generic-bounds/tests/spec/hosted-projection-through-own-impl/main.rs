// `Self::Error` in these impls is `I::Error`, which another impl gives under
// its own where clauses. What the trait declares of the type still holds.
use std::fmt::Debug;

trait ParseError<P>: Sized + Debug {
    type Stream: StreamError;
    fn from_error(position: P, error: Self::Stream) -> Self;
}

trait StreamError {
    fn message(text: &'static str) -> Self;
}

trait Once {
    type Position: Clone;
    type Error: ParseError<Self::Position>;
}

trait Positioned: Once {
    fn position(&self) -> Self::Position;
}

trait Reset: Once {
    fn reset(&mut self) -> Result<(), Self::Error>;
}

type ErrorFor<I> = <<I as Once>::Error as ParseError<<I as Once>::Position>>::Stream;

struct Buffered<I>(I);

impl<I: Positioned> Reset for Buffered<I> {
    fn reset(&mut self) -> Result<(), Self::Error> {
        let error = ErrorFor::<Self>::message("no backtracking");
        Err(Self::Error::from_error(self.0.position(), error))
    }
}

#[cfg(not(no_clause))]
impl<I: Positioned> Once for Buffered<I> {
    type Position = I::Position;
    type Error = I::Error;
}

// `Reset` needs `Buffered<I>: Once`, which its impl does not prove.
#[cfg(no_clause)]
impl<I: Positioned + Copy> Once for Buffered<I> {
    type Position = I::Position;
    type Error = I::Error;
}

struct Text(usize);

#[derive(Debug)]
struct At(#[allow(dead_code)] usize, #[allow(dead_code)] &'static str);

impl StreamError for &'static str {
    fn message(text: &'static str) -> Self {
        text
    }
}

impl ParseError<usize> for At {
    type Stream = &'static str;
    fn from_error(position: usize, error: &'static str) -> At {
        At(position, error)
    }
}

impl Once for Text {
    type Position = usize;
    type Error = At;
}

impl Positioned for Text {
    fn position(&self) -> usize {
        self.0
    }
}

fn main() {
    println!("{:?}", Buffered(Text(3)).reset());
}
