//! The associated type of an impl can name the ones of impls that come
//! after it. The order of impls has no meaning.

use std::ops::Index;

trait Table: Index<usize, Output = Vec<Self::Key>> {
    type Key;

    fn first(&self, at: usize) -> Option<&Self::Key> {
        self[at].first()
    }
}

struct Names(Vec<Vec<String>>);

impl Index<usize> for Names {
    type Output = Vec<<Names as Table>::Key>;

    #[cfg(not(wrong_type))]
    fn index(&self, at: usize) -> &Vec<String> {
        &self.0[at]
    }

    #[cfg(wrong_type)]
    fn index(&self, _at: usize) -> &Vec<u8> {
        &const { Vec::new() }
    }
}

impl Table for Names {
    type Key = String;
}

/// An iterator over what a later impl names through two more.
struct Steps(u32);

impl Iterator for Steps {
    type Item = (<Self as Walks>::Step, <u8 as Wider>::Wide);

    #[cfg(not(wrong_step))]
    fn next(&mut self) -> Option<(Box<u16>, u32)> {
        self.0 = self.0.checked_sub(1)?;
        Some((Box::new(self.0 as u16), self.0 + 1))
    }

    #[cfg(wrong_step)]
    fn next(&mut self) -> Option<(Box<u16>, u16)> {
        None
    }
}

impl Walks for Steps {
    type Step = Box<<u8 as Doubles>::Double>;
}

impl Wider for u8 {
    type Wide = <<u8 as Doubles>::Double as Doubles>::Double;
}

impl Doubles for u16 {
    type Double = u32;
}

impl Doubles for u8 {
    type Double = u16;
}

trait Walks {
    type Step;
}

trait Wider {
    type Wide;
}

trait Doubles {
    type Double;
}

fn main() {
    let names = Names(vec![vec!["one".to_string()], Vec::new()]);
    println!(
        "{:?} {:?} {}",
        names.first(0),
        names.first(1),
        names[0].len()
    );
    println!("{:?}", Steps(3).collect::<Vec<_>>());
}
