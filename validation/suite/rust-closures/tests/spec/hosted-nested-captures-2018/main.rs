// Before edition 2021 a closure captures whole variables. A closure inside a
// `move` closure still writes through the captured `&mut`.
#[cfg(not(shared))]
fn add(counts: &mut (u32, u32)) {
    let mut outer = move || {
        let mut inner = || counts.1 += 1;
        inner();
        inner();
    };
    outer();
}

#[cfg(shared)]
fn add(counts: &(u32, u32)) {
    let mut outer = move || {
        let mut inner = || counts.1 += 1;
        inner();
    };
    outer();
}

struct Part<'a> {
    count: &'a mut u32,
}

fn field(part: Part<'_>) {
    let mut outer = move || {
        let mut inner = || *part.count += 10;
        inner();
    };
    outer();
}

fn main() {
    let mut counts = (1, 1);
    add(&mut counts);
    field(Part {
        count: &mut counts.0,
    });
    println!("{:?}", counts);
    #[cfg(not(not_mut))]
    let mut names = Vec::new();
    #[cfg(not_mut)]
    let names = Vec::new();
    let mut push = move |name: &'static str| {
        let mut inner = || names.push(name);
        inner();
        names.len()
    };
    println!("{} {}", push("one"), push("two"));
}
