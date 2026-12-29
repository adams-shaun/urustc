//! Without an expected type, the branches of a `match` and the elements of
//! an array meet at the type of one of them. That one is moved, and the
//! others are coerced to it, which reborrows a mutable reference.

/// The slice says the type of the `match`, so only the arrays are usable
/// after it.
fn arms(which: u8, one: &mut [u8; 1], two: &mut [u8; 2], longer: &mut [u8]) -> usize {
    let chosen = match which {
        0 => one,
        1 => longer,
        _ => two,
    };
    chosen[0] += 1;
    let length = chosen.len();
    one[0] += 10;
    two[1] += 10;
    #[cfg(longer_after)]
    longer.reverse();
    length
}

fn elements(pair: &mut [u8; 2], longer: &mut [u8]) -> usize {
    let both = [pair, longer];
    both[0][0] = 7;
    both[1][0] = 8;
    let length = both[0].len() + both[1].len();
    pair[1] = 9;
    #[cfg(element_after)]
    longer.reverse();
    length
}

/// The vector reaches the slice through its `Deref`.
fn dereferenced(first: bool, all: &mut Vec<u8>, part: &mut [u8]) {
    let chosen = match first {
        true => all,
        _ => part,
    };
    chosen[0] = 0;
    all.push(4);
    #[cfg(dereferenced_after)]
    part.reverse();
}

/// What the outer `match` does to the value of the inner one is not done to
/// the inner one's arms.
#[allow(unused_parens)]
fn nested(which: u8, a: &mut u8, b: &mut u8, c: &mut u8) {
    let chosen = match which {
        0 => a,
        _ => match which {
            1 => b,
            _ => (c),
        },
    };
    *chosen += 1;
    *c += 1;
    #[cfg(inner_after)]
    {
        *b += 1;
    }
}

fn lone(which: bool, a: &mut u8, b: &mut u8) {
    let chosen = match which {
        true => a,
        _ => match *b {
            0 => return,
            _ => b,
        },
    };
    *chosen += 1;
    #[cfg(lone_after)]
    {
        *b += 1;
    }
}

/// An expected type is the target of every branch, and so none is moved.
fn expected(which: bool, pair: &mut [u8; 2], longer: &mut [u8]) {
    let chosen: &mut [u8] = if which { pair } else { longer };
    chosen[0] += 1;
    pair[1] += 1;
    longer[1] += 1;
}

fn main() {
    let (mut one, mut two, mut three) = ([1], [2, 3], [4, 5, 6]);
    let lengths = [0, 1, 2].map(|which| arms(which, &mut one, &mut two, &mut three));
    println!("{lengths:?} {one:?} {two:?} {three:?}");
    println!("{} {two:?} {three:?}", elements(&mut two, &mut three));
    let mut all = vec![1, 2];
    dereferenced(true, &mut all, &mut three);
    dereferenced(false, &mut all, &mut three);
    println!("{all:?} {three:?}");
    let (mut a, mut b, mut c) = (1, 1, 1);
    for which in 0..3 {
        nested(which, &mut a, &mut b, &mut c);
    }
    lone(true, &mut a, &mut b);
    lone(false, &mut a, &mut b);
    println!("{a} {b} {c}");
    expected(true, &mut two, &mut three);
    expected(false, &mut two, &mut three);
    println!("{two:?} {three:?}");
}
