// The object must be `Send`, which `Shared` is only when it refers to a
// static.

trait Get {
    fn get(&self) -> u32;
}

struct Shared<'a> {
    count: &'a u32,
    _address: *const u32,
}

unsafe impl Send for Shared<'static> {}

impl Get for Shared<'_> {
    fn get(&self) -> u32 {
        *self.count
    }
}

fn main() {
    let count = 3;
    let shared = Shared { count: &count, _address: &count };
    let object: Box<dyn Get + Send + '_> = Box::new(shared);
    println!("{}", object.get());
}
