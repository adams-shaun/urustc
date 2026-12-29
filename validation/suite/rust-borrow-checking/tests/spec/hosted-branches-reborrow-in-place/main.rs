//! Branches coerce to an annotated type one by one, also inside a block and
//! where the annotation leaves a part open (`&[_]`). A mutable reference is
//! then reborrowed, not moved, and is usable again after the last use of the
//! result. Without a type to coerce to (`_`), a block moves its value.

fn choose(first: bool, a: &mut Vec<u32>, b: &mut Vec<u32>) -> usize {
    let part: &mut [_] = { if first { a } else { b } };
    part[0] += 1;
    let count = part.len();
    a.push(4);
    b.push(5);

    let (part, count): (&[_], usize) = (
        match count {
            2 => {
                if first {
                    a
                } else {
                    b
                }
            }
            _ => &[],
        },
        count,
    );
    let count = count + part.len();
    a.push(6);
    b.push(7);

    let part: &[_] = loop {
        break if first { b } else { a };
    };
    let count = count + part.len();
    a.push(8);

    #[cfg(moved)]
    {
        let part: _ = { if first { a } else { b } };
        println!("{}", part.len());
        a.push(9);
    }
    #[cfg(read)]
    {
        let part: &[_] = { if first { a } else { b } };
        a.push(9);
        println!("{}", part.len());
    }
    count
}

/// The parts may name different lifetimes: each branch is read through a
/// shared reference to a `&'a str`.
fn read<'a>(first: bool, a: &mut &'static str, b: &mut &'a str) -> usize {
    let part: &&str = if first { a } else { b };
    #[cfg(invariant)]
    let part: &mut &str = if first { a } else { b };
    let count = part.len();
    *a = "none";
    count
}

fn main() {
    let (mut a, mut b) = (vec![1, 2], vec![3]);
    println!("{}", choose(true, &mut a, &mut b));
    println!("{a:?} {b:?}");
    println!("{}", choose(false, &mut a, &mut b));
    println!("{a:?} {b:?}");
    let text = String::from("text");
    let (mut fixed, mut short) = ("fixed", &text[..]);
    println!("{}", read(true, &mut fixed, &mut short));
    println!("{}", read(false, &mut fixed, &mut short));
    println!("{fixed} {short}");
}
