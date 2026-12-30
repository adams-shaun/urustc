//! Tables whose initializers name thousands of statics that come after them,
//! by address and by value, and two statics that name each other.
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

static CELLS: [[[[[&AtomicU16; 8]; 8]; 8]; 8]; 4] = [
    cells!(x x x x),
    cells!(x x x x),
    cells!(x x x x),
    cells!(x x x x),
];

/// The sum of as many, each of which has the value of another one.
macro_rules! sum {
    () => {{
        static VALUE: u32 = ONE;
        static ONE: u32 = 1;
        VALUE
    }};
    (x $($more:tt)*) => {
        sum!($($more)*) + sum!($($more)*) + sum!($($more)*) + sum!($($more)*)
            + sum!($($more)*) + sum!($($more)*) + sum!($($more)*) + sum!($($more)*)
    };
}

static SUM: u32 = {
    let sum = sum!(x x x x);
    sum + FIRST.value
};

struct Link {
    value: u32,
    next: Option<&'static Link>,
}

static FIRST: Link = Link {
    value: 1000,
    next: Some(&SECOND),
};
static SECOND: Link = Link {
    value: 1,
    next: Some(&FIRST),
};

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
    let all: u64 = cells()
        .iter()
        .map(|cell| u64::from(cell.load(Relaxed)))
        .sum();
    println!("{} cells with {all}", cells().len());
    println!("{SUM}");
    let around = FIRST.next.and_then(|link| link.next);
    println!("{}", around.is_some_and(|link| std::ptr::eq(link, &FIRST)));
}
