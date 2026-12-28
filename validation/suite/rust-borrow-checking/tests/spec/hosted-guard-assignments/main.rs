//! While a guard runs, the matched place must keep its value, whole and in
//! parts. While an index is evaluated, a slice that was indexed before it
//! must stay where it is.

struct Outer {
    pair: (u8, u8),
    other: u8,
}

fn guarded(mut outer: Outer) -> u8 {
    match outer.pair {
        // Another field, and a place inside the guard, are free.
        (1, second)
            if {
                outer.other = 5;
                let mut copy = outer.pair;
                copy.0 = second;
                copy.0 == 2
            } =>
        {
            // The arm itself may assign.
            outer.pair.0 = outer.other;
            outer.pair.0
        }
        (first, _) => first,
    }
}

type Rows<'a> = &'a [&'a [u8]];

/// The whole index comes before the outer slice is read.
#[allow(unused_assignments)]
fn before<'a>(mut rows: Rows<'a>, other: Rows<'a>) -> u8 {
    rows[{
        rows = other;
        0
    }][1]
}

/// `rows[1]` is an element of a slice, and `rows` stays while the next index
/// is evaluated. What it reaches may change, and an index that does not
/// complete may leave anything behind.
fn between<'a>(rows: &mut [&'a mut [u8]], other: &'a mut [u8]) -> u8 {
    let mut spare = 0;
    let value = rows[1][{
        rows[1][0] = 7;
        spare += 1;
        0
    }];
    rows[1] = other;
    value + spare
}

fn leaves<'a>(mut rows: Rows<'a>, other: Rows<'a>, stop: bool) -> usize {
    let value = rows[1][{
        if stop {
            rows = other;
            return rows.len();
        }
        0
    }];
    value.into()
}

/// An array has no bounds to compare.
fn array<'a>(mut rows: &'a [&'a [u8]; 1], other: &'a [&'a [u8]; 1]) -> u8 {
    rows[0][{
        rows = other;
        1
    }]
}

#[cfg(field)]
fn field(mut outer: Outer) {
    match outer.pair {
        (1, _)
            if {
                outer.pair.0 = 2;
                false
            } => {}
        _ => {}
    }
}

#[cfg(parent)]
fn parent(mut outer: Outer) {
    match outer {
        Outer { pair: (1, _), .. }
            if {
                outer.pair.0 = 2;
                false
            } => {}
        _ => {}
    }
}

#[cfg(payload)]
fn payload(mut value: (Option<u8>, u8)) {
    match value.0 {
        None => {}
        Some(_)
            if {
                value.0 = None;
                false
            } => {}
        Some(_) => {}
    }
}

#[cfg(index)]
fn index<'a>(mut rows: Rows<'a>, other: Rows<'a>) -> u8 {
    rows[1][{
        rows = other;
        0
    }]
}

/// The write to an element does not end what holds `rows`.
#[cfg(element)]
fn element<'a>(mut rows: &'a mut [&'a mut [u8]], other: &'a mut [&'a mut [u8]]) -> u8 {
    rows[0][{
        rows[0][0] = 1;
        rows = other;
        0
    }]
}

#[cfg(third)]
fn third<'a>(mut rows: &'a [Rows<'a>], other: &'a [Rows<'a>]) -> u8 {
    rows[1][0][{
        if other.len() == 2 {
            rows = other;
        }
        0
    }]
}

fn main() {
    println!(
        "{}",
        guarded(Outer {
            pair: (1, 2),
            other: 0
        })
    );
    println!(
        "{}",
        guarded(Outer {
            pair: (1, 3),
            other: 0
        })
    );

    let (one, two): (&[&[u8]], &[&[u8]]) = (&[&[1, 2], &[3, 4]], &[&[5, 6], &[7, 8]]);
    println!("{}", before(one, two));
    println!("{} {}", leaves(one, two, true), leaves(one, two, false));
    println!("{}", array(&[&[1, 2]], &[&[5, 6]]));
    println!("{}", between(&mut [&mut [1, 2], &mut [3, 4]], &mut [9]));
}
