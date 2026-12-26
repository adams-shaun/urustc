// The pattern takes the borrow of `counts` out of a boxed value.

enum Seen<'a> {
    Some(&'a i32),
    None,
}

fn main() {
    let counts = vec![1, 2];
    let boxed = Box::new(Seen::Some(&counts[0]));
    let first = match *boxed {
        Seen::Some(first) => first,
        Seen::None => return,
    };
    drop(counts);
    println!("{first}");
}
