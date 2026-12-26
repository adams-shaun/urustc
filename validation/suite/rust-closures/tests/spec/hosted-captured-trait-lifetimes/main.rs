// `Shared` can be sent and cloned only when it refers to a static. A closure
// that captured one can be exactly then.

struct Shared<'a> {
    count: &'a u32,
    _address: *const u32,
}

impl<'a> Shared<'a> {
    fn new(count: &'a u32) -> Shared<'a> {
        Shared { count, _address: count }
    }

    fn get(&self) -> u32 {
        *self.count
    }
}

unsafe impl Send for Shared<'static> {}

impl Clone for Shared<'static> {
    fn clone(&self) -> Self {
        Shared::new(self.count)
    }
}

static LIMIT: u32 = 7;

fn sent<F: Fn() -> u32 + Send>(read: F) -> u32 {
    read()
}

fn cloned<F: Fn() -> u32 + Clone>(read: F) -> u32 {
    read.clone()() + read()
}

// Its bound says the same of an unknown lifetime.
fn assumed<'a>(shared: Shared<'a>) -> u32
where
    Shared<'a>: Send,
{
    sent(move || shared.get())
}

fn main() {
    let shared = Shared::new(&LIMIT);
    let read = move || shared.get();
    println!("{}", cloned(&read));
    println!("{}", cloned(read.clone()));
    let nested = move || read() + 1;
    println!("{}", [Some(nested.clone())].clone().iter().flatten().map(|f| f()).sum::<u32>());
    let object: Box<dyn Fn() -> u32 + Send> = Box::new(nested);
    println!("{}", object());
    println!("{}", assumed(Shared::new(&LIMIT)));
    let shared = Shared { count: &LIMIT, _address: &LIMIT };
    println!("{}", sent(move || shared.get() + 2));

    // Another closure asks nothing of what it captured.
    let count = 3;
    let shared = Shared::new(&count);
    let read = move || shared.get();
    println!("{}", read() + read());
}
