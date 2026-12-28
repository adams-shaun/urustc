// Array lengths come from functions whose patterns borrow storage mutably: a
// store through such a binding changes the value that was matched.
struct Counter {
    left: usize,
    taken: (usize, Option<usize>),
}

const fn step(counter: &mut Counter) -> bool {
    match counter {
        Counter { left: 0, .. } => false,
        Counter {
            left,
            taken: (count, last),
        } => {
            *last = Some(*left);
            *left -= 1;
            *count += 1;
            true
        }
    }
}

const fn steps(left: usize) -> usize {
    let mut counter = Counter {
        left,
        taken: (0, None),
    };
    while step(&mut counter) {}
    let (count, Some(last)) = counter.taken else {
        return 0;
    };
    count * 10 + last
}

const fn ends() -> usize {
    let mut digits = [0; 5];
    let [first, middle @ .., last] = &mut digits;
    *first = middle.len();
    middle[1] = 4;
    core::mem::swap(first, last);
    let mut value = 0;
    let mut at = 0;
    while at < digits.len() {
        value = value * 10 + digits[at];
        at += 1;
    }
    value
}

const fn by_binding() -> usize {
    let mut pair = (Some(2), 3);
    if let (Some(ref mut one), ref two) = pair {
        *one += *two;
    }
    match pair {
        (Some(ref mut one), _) => *one += 1,
        (None, _) => {}
    }
    pair.0.unwrap() * pair.1
}

#[cfg(wrong_length)]
const WRONG: [u8; 32] = [0; steps(3)];

#[cfg(out_of_range)]
const WRONG: [u8; {
    let mut digits = [1, 2];
    let [first, ..] = &mut digits;
    *first = 2;
    digits[digits[0]]
}] = [0; 2];

fn main() {
    let counted: [u8; 31] = [0; steps(3)];
    let digits: [u8; 403] = [0; ends()];
    let bound: [u8; 18] = [0; by_binding()];
    println!("{} {} {}", counted.len(), digits.len(), bound.len());
}
