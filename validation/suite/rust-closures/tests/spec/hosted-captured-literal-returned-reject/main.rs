// The returned closure holds a borrow of the local `count` in the struct
// that it captured.

struct Seen<'a> {
    count: &'a u32,
}

fn reader() -> impl Fn() -> u32 {
    let count = 4;
    let seen = Seen { count: &count };
    move || {
        let seen = &seen;
        *seen.count
    }
}

fn main() {
    println!("{}", reader()());
}
