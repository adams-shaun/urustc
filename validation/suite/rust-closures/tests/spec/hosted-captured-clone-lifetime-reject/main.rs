// `Shared` is `Clone` only when it refers to a static. The closure inside the
// `Option` captured one that refers to the local `count`.

struct Shared<'a> {
    count: &'a u32,
    _address: *const u32,
}

fn get(shared: &Shared) -> u32 {
    *shared.count
}

impl Clone for Shared<'static> {
    fn clone(&self) -> Self {
        Shared { ..*self }
    }
}

fn main() {
    let count = 3;
    let shared = Shared { count: &count, _address: &count };
    let read = Some(move || get(&shared));
    println!("{}", read.clone().unwrap()());
}
