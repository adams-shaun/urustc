//! `Read::read` and `Read::read_buf` are both provided since Rust 1.101,
//! each by a call of the other. The trait still requires one of them: it is
//! marked `#[rustc_must_implement_one_of(read_buf, read)]`, and an
//! implementation with neither would never return.

use std::io::{Read, Result};

struct Countdown(u8);

impl Read for Countdown {
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        let mut written = 0;
        while self.0 > 0 && written < buffer.len() {
            buffer[written] = self.0;
            self.0 -= 1;
            written += 1;
        }
        Ok(written)
    }
}

/// An implementation for a type parameter needs one too.
struct Twice<R>(R);

impl<R: Read> Read for Twice<R> {
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        let read = self.0.read(buffer)?;
        buffer[..read].iter_mut().for_each(|byte| *byte *= 2);
        Ok(read)
    }
}

struct Silent;

#[cfg(neither)]
impl Read for Silent {}

// Another provided method does not help.
#[cfg(other)]
impl Read for Silent {
    fn read_to_end(&mut self, _: &mut Vec<u8>) -> Result<usize> {
        Ok(0)
    }
}

fn main() -> Result<()> {
    let Silent = Silent;
    let mut bytes = Vec::new();
    Countdown(5).read_to_end(&mut bytes)?;
    println!("{bytes:?}");
    let mut exact = [0; 3];
    Twice(Countdown(4)).read_exact(&mut exact)?;
    println!("{exact:?}");
    Ok(())
}
