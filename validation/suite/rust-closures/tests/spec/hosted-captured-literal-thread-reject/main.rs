// A thread can run for longer than `main`, whose local `count` the captured
// struct borrows.

struct Seen<'a> {
    count: &'a u32,
}

fn read(seen: &Seen) -> u32 {
    *seen.count
}

fn main() {
    let count = 4;
    let seen = Seen { count: &count };
    let thread = std::thread::spawn(move || read(&seen));
    println!("{}", thread.join().unwrap());
}
