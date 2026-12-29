//! A shift by too much is the code's to report. The promoted value that a
//! reference to it names exists all the same.
#![allow(dead_code)]

#[cfg(not(REPORTED))]
#[allow(arithmetic_overflow)]
fn wide() -> &'static i64 {
    &(-3i64 >> 65u8)
}

#[allow(arithmetic_overflow)]
fn pair(ask: bool) -> &'static [i32; 2] {
    if ask {
        &[1 << 40, 3 >> -1i8]
    } else {
        &[1 << 4, 48 >> 4i8]
    }
}

#[cfg(REPORTED)]
fn wide() -> &'static i64 {
    &(-3i64 >> 65u8)
}

// A constant's own shift is evaluated with the check.
#[cfg(EVALUATED)]
const SHIFTED: &i64 = &(-3i64 >> 65u8);

fn main() {
    println!("{:?}", pair(false));
    // Neither side runs.
    if std::env::args().count() > 5 {
        println!("{} {:?}", wide(), pair(true));
    }
    #[cfg(EVALUATED)]
    println!("{SHIFTED}");
}
