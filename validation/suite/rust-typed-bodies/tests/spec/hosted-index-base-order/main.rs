//! `base[index]`: the place `base` is read after the index is evaluated. An
//! index that gives a reference on the way another value selects from the new
//! one. The bounds of elements inside the base are compared before.

use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Debug)]
struct Row {
    cells: [u32; 3],
    list: Box<[u32]>,
}

fn row(start: u32) -> Row {
    Row {
        cells: [start, start + 1, start + 2],
        list: Box::new([start + 3, start + 4]),
    }
}

struct Grid {
    row: Box<Row>,
    rows: [Box<Row>; 2],
}

impl Grid {
    fn new() -> Grid {
        Grid {
            row: Box::new(row(0)),
            rows: [Box::new(row(10)), Box::new(row(20))],
        }
    }

    /// Frees every row the grid had.
    fn renew(&mut self) -> usize {
        self.row = Box::new(row(100));
        self.rows = [Box::new(row(200)), Box::new(row(300))];
        1
    }

    fn cell(&mut self) -> u32 {
        self.row.cells[self.renew()]
    }

    fn listed(&mut self) -> u32 {
        self.row.list[self.renew()]
    }

    /// An element of an array lies between the reference and the index.
    fn among(&mut self, at: usize) -> u32 {
        self.rows[at].cells[self.renew() + 1]
    }

    fn store(&mut self) {
        self.row.cells[self.renew()] = 7;
        self.rows[0].cells[self.renew()] += 7;
    }

    fn borrow(&mut self) -> &mut u32 {
        &mut self.row.cells[self.renew()]
    }
}

struct Holder<'a> {
    table: &'a [[u8; 2]; 2],
}

fn references() {
    let (one, two) = ([[1, 2], [3, 4]], [[5, 6], [7, 8]]);
    let mut table = &one;
    print!(
        "{} ",
        table[1][{
            table = &two;
            0
        }]
    );
    let mut holder = Holder { table: &one };
    print!(
        "{} ",
        holder.table[1][{
            holder.table = &two;
            1
        }]
    );
    let other = Holder { table: &one };
    let mut chosen = &holder;
    print!(
        "{} ",
        chosen.table[0][{
            chosen = &other;
            0
        }]
    );
    let mut pointer = &raw const one;
    print!("{} ", unsafe {
        (*pointer)[0][{
            pointer = &two;
            0
        }]
    });

    // The first index is a value: a later change of `at` is not seen.
    let (mut at, mut table) = (0, &one);
    println!(
        "{}",
        table[at][{
            at = 1;
            table = &two;
            at
        }]
    );
}

fn captured() {
    let (one, two) = ([[1, 2], [3, 4]], [[5, 6], [7, 8]]);
    let mut table = &one;
    let mut by_reference = || {
        table[1][{
            table = &two;
            1
        }]
    };
    let first = by_reference();
    let mut owned = Box::new(one);
    let mut by_value = move || {
        owned[1][{
            owned = Box::new(two);
            0
        }] + owned[0][0]
    };
    println!("{} {} {}", first, by_value(), table[0][0]);
}

/// The first bounds check fails before the second index runs.
fn failing(at: usize) {
    let (one, two) = ([[1, 2], [3, 4]], [[5, 6], [7, 8]]);
    let (mut table, mut runs) = (&one, 0);
    let result = catch_unwind(AssertUnwindSafe(|| {
        table[at][{
            runs += 1;
            table = &two;
            0
        }]
    }));
    println!("{:?} {}", result.ok(), runs);
}

/// The index leaves the expression on some paths.
fn leaving<'a>(mut row: &'a Row, other: &'a Row) -> u32 {
    let mut turns = 0;
    while turns < 5 {
        turns += 1;
        let cell = row.cells[{
            row = other;
            match turns {
                1 => continue,
                3 => break,
                _ => 2,
            }
        }];
        assert_eq!(cell, other.cells[2]);
    }
    row.cells[0] + turns
}

fn main() {
    println!("{} {}", Grid::new().cell(), Grid::new().listed());
    println!("{} {}", Grid::new().among(0), Grid::new().among(1));
    let mut grid = Grid::new();
    grid.store();
    println!("{:?} {:?}", grid.row.cells, grid.rows[0].cells);
    *grid.borrow() = 9;
    println!("{:?}", grid.row);
    references();
    captured();
    std::panic::set_hook(Box::new(|_| {}));
    failing(1);
    if cfg!(panic = "unwind") {
        failing(2);
    } else {
        // Nothing can catch a panic here.
        println!("None 0");
    }
    println!("{}", leaving(&row(1), &row(50)));
}
