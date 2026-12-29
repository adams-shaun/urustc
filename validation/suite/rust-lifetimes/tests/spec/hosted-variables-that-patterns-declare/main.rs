// `let (kept, count);` declares variables that get their values later. The
// lifetimes in their types are inferred from all these values, also where the
// first one, `Entry::Empty`, names none.

#[derive(Clone, Copy)]
enum Entry<'a> {
    Empty,
    Full(&'a str),
}

trait Size {
    fn size(&self) -> usize;
}

impl Size for Entry<'_> {
    fn size(&self) -> usize {
        match self {
            Entry::Empty => 0,
            Entry::Full(text) => text.len(),
        }
    }
}

struct Report<E: Size> {
    entry: E,
}

impl<E: Size> Drop for Report<E> {
    fn drop(&mut self) {
        println!("size {}", self.entry.size());
    }
}

fn longest<'a>(words: &[&'a str]) -> Entry<'a> {
    let (mut found, mut size);
    found = Entry::Empty;
    size = 0;
    for word in words {
        if word.len() > size {
            found = Entry::Full(word);
            size = word.len();
        }
    }
    found
}

#[cfg(longer)]
fn wrong() {
    let (mut kept, count);
    kept = Entry::Empty;
    println!("{}", kept.size());
    {
        let text = String::from("gone");
        kept = Entry::Full(&text);
        count = 1;
    }
    println!("{} {count}", kept.size());
}

#[cfg(in_an_option)]
fn wrong() {
    let [mut kept, other];
    kept = Some(Entry::Empty);
    other = kept;
    {
        let text = String::from("gone");
        kept = Some(Entry::Full(&text));
    }
    println!("{:?}", kept.or(other).map(|entry| entry.size()));
}

#[cfg(dropped_first)]
fn wrong() {
    let (mut report, text);
    report = Report {
        entry: Entry::Empty,
    };
    text = String::from("gone");
    report.entry = Entry::Full(&text);
}

#[cfg(by_a_type)]
fn wrong() {
    let (mut kept, count): (Entry<'_>, u8);
    kept = Entry::Empty;
    println!("{}", kept.size());
    {
        let text = String::from("gone");
        kept = Entry::Full(&text);
        count = 1;
    }
    println!("{} {count}", kept.size());
}

fn main() {
    println!("{}", longest(&["one", "three", "two"]).size());
    let (text, mut report);
    text = String::from("four");
    report = Report {
        entry: Entry::Empty,
    };
    println!("{}", report.entry.size());
    report.entry = Entry::Full(&text);
    #[cfg(any(longer, in_an_option, dropped_first, by_a_type))]
    wrong();
}
