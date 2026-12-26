// The bound gives the reference to the state a new lifetime at each call.
// The closure leaves out the type of that input, but it still cannot keep
// the reference for longer than the call.

struct Names<'a> {
    list: &'a [&'a str],
}

fn twice<S>(mut state: S, mut step: impl FnMut(&mut S, usize)) {
    step(&mut state, 1);
    step(&mut state, 2);
}

fn main() {
    let words = ["one", "two"];
    let mut kept = Vec::new();
    twice(Names { list: &words }, |names, _by: usize| kept.push(names));
    println!("{}", kept.iter().map(|names| names.list.len()).sum::<usize>());
}
