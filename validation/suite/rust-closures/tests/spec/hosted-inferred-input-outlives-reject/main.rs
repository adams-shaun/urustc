// The closure's input has the type of a struct expression that does not
// name its lifetime. It is the lifetime of `count`'s borrow all the same,
// so the closure cannot keep the reference in the struct for longer.

struct Seen<'a> {
    count: &'a u32,
}

fn main() {
    let mut kept: Option<&u32> = None;
    {
        let count = 4;
        let seen = Some(Seen { count: &count });
        seen.map(|seen| kept = Some(seen.count));
    }
    println!("{kept:?}");
}
