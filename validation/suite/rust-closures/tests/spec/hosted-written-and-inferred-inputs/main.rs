// A closure may write the types of some inputs and leave the others to the
// callable bound. An input that is left out can have a type with a lifetime
// of its own, here from a struct expression that does not name it. The bound
// still gives the reference to it a new lifetime at each call.

struct Names<'a> {
    list: &'a [&'a str],
    used: usize,
}

impl<'a> Names<'a> {
    fn next(&mut self) -> Option<&'a str> {
        self.used += 1;
        self.list.get(self.used - 1).copied()
    }
}

fn twice<S>(mut state: S, step: impl Fn(&mut S, usize)) -> S {
    step(&mut state, 1);
    step(&mut state, 2);
    state
}

// The state comes from another closure, and the item is decided by what the
// closure writes.
fn collect<S, T: Default>(
    count: usize,
    start: impl Fn() -> S,
    make: impl Fn(&mut S, usize, &mut T),
) -> Vec<T> {
    let mut state = start();
    let mut items = Vec::new();
    for at in 0..count {
        let mut item = T::default();
        make(&mut state, at, &mut item);
        items.push(item);
    }
    items
}

fn look<S>(state: S, see: impl Fn(&S, &str) -> usize) -> usize {
    see(&state, "one") + see(&state, "three")
}

fn main() {
    let text = String::from("one two three");
    let words: Vec<&str> = text.split(' ').collect();

    let state = Names { list: &words, used: 0 };
    let state = twice(state, |names, by: usize| names.used += by);
    println!("{}", state.used);

    let made = collect(
        4,
        || Names { list: &words, used: 0 },
        |names, at, item: &mut Vec<(usize, String)>| {
            item.extend(names.next().map(|name| (at, name.to_string())));
        },
    );
    println!("{made:?}");

    // The struct can be a part of the input's type.
    let pair = twice((Names { list: &words, used: 1 }, 0), |pair, by: usize| {
        pair.1 += by * pair.0.next().map_or(0, str::len);
    });
    println!("{}", pair.1);

    let found = look(Names { list: &words, used: 0 }, |names, word: &str| {
        names.list.iter().position(|name| *name == word).unwrap()
    });
    println!("{found}");
}
