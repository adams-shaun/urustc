//! A program with 32,768 statics, which are more sections than an ordinary
//! object can have.
use std::sync::atomic::{AtomicU16, Ordering::Relaxed};

/// Eight times as many cells for each `x`, every one a static of its own.
macro_rules! cells {
    () => {{
        static CELL: AtomicU16 = AtomicU16::new(1);
        &CELL
    }};
    (x $($more:tt)*) => {
        [
            cells!($($more)*), cells!($($more)*), cells!($($more)*), cells!($($more)*),
            cells!($($more)*), cells!($($more)*), cells!($($more)*), cells!($($more)*),
        ]
    };
}

static CELLS: [[[[[&AtomicU16; 8]; 8]; 8]; 8]; 8] = cells!(x x x x x);

fn main() {
    let cells = || {
        CELLS
            .as_flattened()
            .as_flattened()
            .as_flattened()
            .as_flattened()
    };
    for (number, cell) in cells().iter().enumerate() {
        cell.fetch_add(number as u16, Relaxed);
    }
    let sum: u64 = cells()
        .iter()
        .map(|cell| u64::from(cell.load(Relaxed)))
        .sum();
    println!("{} {sum}", cells().len());
}
