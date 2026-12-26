// A closure captures a struct whose expression does not name its lifetime.
// The closure borrows what the struct does, for as long as it lives.

struct Seen<'a> {
    count: &'a u32,
}

static LIMIT: u32 = 7;

fn reader<'a>(count: &'a u32) -> impl Fn() -> u32 + 'a {
    let seen = Seen { count };
    move || *seen.count
}

fn boxed<'a>(count: &'a u32) -> Box<dyn Fn() -> u32 + 'a> {
    let seen = [Some(Seen { count })];
    Box::new(move || seen.iter().flatten().map(|seen| *seen.count).sum())
}

fn main() {
    let count = 4;
    println!("{} {}", reader(&count)(), boxed(&count)());

    // The closure ends before the variable that it borrows.
    let total = {
        let more = count + 1;
        let seen = Seen { count: &more };
        let add = move |by: u32| *seen.count + by;
        add(1) + add(2)
    };
    println!("{total}");

    // One that borrows a static can be kept anywhere.
    let seen = Seen { count: &LIMIT };
    let limit: Box<dyn Fn() -> u32 + 'static> = Box::new(move || *seen.count);
    println!("{}", limit());
}
