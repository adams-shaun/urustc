// An annotated input's lifetime is the call's own: a value under it cannot
// leave the closure, and the error is at the expression that lets it out.

fn longest<'a>(words: &[&'a str]) -> &'a str {
    let mut best = "";
    let mut keep = |word: &'a str| {
        if word.len() > best.len() {
            best = word;
        }
    };
    for word in words {
        keep(word);
    }
    best
}

fn lengths(words: &[&str]) -> Vec<usize> {
    let mut found = Vec::new();
    let mut keep = |word: &str| {
        let length = word.len();
        found.push(length);
    };
    words.iter().for_each(|word| keep(word));
    found
}

#[cfg(result)]
fn result() {
    let trimmed = |word: &str| {
        let shown = word.len();
        println!("{shown}");
        word.trim()
    };
    trimmed("a");
}

#[cfg(early)]
fn early() {
    let first = |word: &str| {
        if word.is_empty() {
            return word;
        }
        panic!("no word")
    };
    first("a");
}

#[cfg(generic)]
fn generic<T>(value: T) {
    let pair = |value: &T| {
        let count = 1;
        (value, count)
    };
    pair(&value);
}

#[cfg(stored)]
fn stored() {
    let mut last = None;
    let mut keep = |word: &str| {
        println!("{word}");
        last = Some(word);
    };
    keep("a");
}

#[cfg(listed)]
fn listed() {
    let mut words: Vec<&str> = Vec::new();
    let mut keep = |word: &str| {
        println!("{word}");
        words.push(word);
    };
    keep("a");
}

fn main() {
    let words = ["one", "three", "four"];
    println!("{} {:?}", longest(&words), lengths(&words));
}
