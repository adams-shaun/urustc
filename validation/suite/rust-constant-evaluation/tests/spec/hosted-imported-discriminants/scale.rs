//! Enums whose discriminants are written, counted on and negative.

#[derive(Clone, Copy)]
pub enum Level {
    Low = 5,
    Middle,
    High = 12,
}

#[derive(Clone, Copy)]
#[repr(i8)]
pub enum Offset {
    Below = -3,
    Next,
    Above = 7,
}

const START: isize = 2;

#[derive(Clone, Copy)]
pub enum Step {
    First = START * 2,
    Second,
}
