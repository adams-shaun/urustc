// A closure that owns a captured binding may change it only when the binding
// is `mut`. What a captured `&mut` points to may change in any case.
struct Log {
    names: Vec<&'static str>,
}

impl Log {
    #[cfg(not(not_mut_field))]
    fn recorder(mut self) -> impl FnMut(&'static str) -> usize {
        move |name| {
            self.names.push(name);
            self.names.len()
        }
    }
    #[cfg(not_mut_field)]
    fn recorder(self) -> impl FnMut(&'static str) -> usize {
        move |name| {
            self.names.push(name);
            self.names.len()
        }
    }
}

fn twice(
    #[cfg(not(not_mut_call))] mut step: impl FnMut(),
    #[cfg(not_mut_call)] step: impl FnMut(),
) {
    let mut both = move || {
        step();
        step();
    };
    both();
}

fn through_reference(count: &mut u32) {
    let mut outer = move || {
        let mut inner = || *count += 1;
        inner();
        inner();
    };
    outer();
}

fn main() {
    #[cfg(not(not_mut))]
    let mut names = vec!["one"];
    #[cfg(not_mut)]
    let names = vec!["one"];
    let mut push = move |name| {
        names.push(name);
        names.len()
    };
    println!("{} {}", push("two"), push("three"));

    #[cfg(not(not_mut_nested))]
    let mut total = 0;
    #[cfg(not_mut_nested)]
    let total = 0;
    let mut add = move |n: i32| {
        let mut step = || total += n;
        step();
        step();
        total
    };
    println!("{} {}", add(2), add(3));

    let mut record = Log { names: Vec::new() }.recorder();
    println!("{} {}", record("a"), record("b"));

    let mut count = 0;
    twice(|| count += 1);
    through_reference(&mut count);
    println!("{count}");
}
