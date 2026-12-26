// `Shared` is `Send` only when it refers to a static, but the closure
// captured one that refers to the local `count`.

struct Shared<'a> {
    count: &'a u32,
    _address: *const u32,
}

fn get(shared: &Shared) -> u32 {
    *shared.count
}

unsafe impl Send for Shared<'static> {}

fn main() {
    let count = 3;
    let shared = Shared { count: &count, _address: &count };
    std::thread::scope(|scope| {
        scope.spawn(move || get(&shared));
    });
}
