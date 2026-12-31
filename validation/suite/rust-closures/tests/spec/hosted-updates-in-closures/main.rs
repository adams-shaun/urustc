//! What a closure takes from the base of `S { field, ..base }`: the fields
//! that are not written, each by its own type.

struct Name(String);

/// Not `Copy`, but every field except `name` is.
struct Row {
    a: u32,
    b: u32,
    name: Option<Name>,
}

struct Pair<T> {
    left: T,
    right: Vec<T>,
    n: u8,
}

struct Table {
    row: Row,
    made: u64,
}

fn both(make: impl Fn(u32) -> Row) -> u32 {
    make(1).a * 10 + make(2).b
}

impl Row {
    /// The outer closure makes one that copies from the same `self`.
    fn copies<'s>(&'s self, counts: &'s [u32]) -> impl Iterator<Item = Row> + 's {
        let all = counts.iter().flat_map(move |&n| {
            (0..n).map(move |a| Row {
                a,
                name: None,
                ..*self
            })
        });
        let last = self.name.is_some().then_some(Row {
            name: None,
            ..*self
        });
        all.chain(last)
    }
}

fn main() {
    let row = Row {
        a: 1,
        b: 2,
        name: Some(Name("x".to_string())),
    };
    let by_value = both(|a| Row {
        a,
        name: None,
        ..row
    });
    let r = &row;
    let behind = both(move |a| Row {
        a,
        name: None,
        ..*r
    });
    let sum: u32 = row.copies(&[2, 3]).map(|q| q.a * 10 + q.b).sum();
    println!("{by_value} {behind} {sum}");

    // What is written stays where it is, and what is not is copied.
    let pair = Pair {
        left: "l".to_string(),
        right: vec!["r".to_string()],
        n: 3,
    };
    let make = |s: &str| Pair {
        left: s.to_string(),
        right: Vec::new(),
        ..pair
    };
    println!(
        "{}{} {}{:?}",
        make("q").n,
        make("w").left,
        pair.left,
        pair.right
    );

    // Behind a field, a mutable reference, a box and an index.
    let mut table = Table { row, made: 9 };
    let kept = both(|a| Row {
        a,
        name: None,
        ..table.row
    });
    let t = &mut table;
    let mut count = |b| {
        t.made += 1;
        Row {
            b,
            name: None,
            ..t.row
        }
    };
    let counted = count(5).a + count(6).b;
    println!("{kept} {counted} {}", table.made);
    let boxed = Box::new(Row {
        a: 8,
        b: 9,
        name: None,
    });
    let rows = [
        Row { b: 11, ..*boxed },
        Row {
            b: 22,
            name: None,
            ..table.row
        },
    ];
    let indexed = both(|a| Row {
        a,
        name: None,
        ..rows[a as usize - 1]
    });
    println!(
        "{indexed} {}",
        both(|b| Row {
            b,
            name: None,
            ..rows[1]
        })
    );

    // Nothing is left to take: the base can be destroyed before the call.
    let gone = Row {
        a: 0,
        b: 0,
        name: Some(Name(String::new())),
    };
    let all = || Row {
        a: 5,
        b: 6,
        name: None,
        ..gone
    };
    drop(gone);
    println!("{}", all().a + all().b);

    // A field that is not `Copy` is moved, and the others are not.
    let last = Row {
        a: 3,
        b: 4,
        name: Some(Name("n".to_string())),
    };
    #[cfg(twice)]
    both(|a| Row { a, ..last });
    let take = || Row { a: 7, ..last };
    let taken = take();
    #[cfg(moved)]
    println!("{}", last.name.is_some());
    println!("{} {} {}", taken.a, taken.name.unwrap().0, last.a + last.b);

    // The copied field is borrowed as long as the closure is used.
    let mut kept = Row {
        a: 1,
        b: 2,
        name: None,
    };
    let copy = |a| Row {
        a,
        name: None,
        ..kept
    };
    #[cfg(written)]
    {
        kept.b = 5;
    }
    println!("{}", copy(1).b);
    kept.b = 6;
    println!("{}", kept.b + kept.a);
}
