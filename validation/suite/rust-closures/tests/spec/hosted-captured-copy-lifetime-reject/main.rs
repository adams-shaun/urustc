// A `move` closure copies a captured value whose type is `Copy`. This
// one is only when it refers to a static.

struct Shared<'a> {
    count: &'a u32,
}

impl Clone for Shared<'_> {
    fn clone(&self) -> Self {
        Shared { count: self.count }
    }
}

impl Copy for Shared<'static> {}

fn get(shared: &Shared) -> u32 {
    *shared.count
}

fn main() {
    let count = 3;
    let shared = Shared { count: &count };
    let read = move || get(&shared);
    println!("{}", read());
}
