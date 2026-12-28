// Another crate reads and builds the fields with the lifetime of the value.
use map::{Entry, Map, Pair};

#[cfg(not(static_read))]
fn read<'a>(entry: Entry<'a, String>) -> &'a String {
    entry.value
}

#[cfg(static_read)]
fn read<'a>(entry: Entry<'a, String>) -> &'static String {
    entry.value
}

#[cfg(static_pattern)]
fn taken<'a>(pair: Pair<'a, String>) -> &'static String {
    let Pair(value, _) = pair;
    value
}

#[cfg(not(static_literal))]
fn literal<'a>(value: &'a String) -> Entry<'a, String> {
    Entry { value }
}

#[cfg(static_literal)]
fn literal<'a>(value: &'a String) -> Entry<'static, String> {
    Entry { value }
}

#[cfg(not(static_tuple))]
fn tuple<'a>(value: &'a String) -> Pair<'a, String> {
    Pair(value, 2)
}

#[cfg(static_tuple)]
fn tuple<'a>(value: &'a String) -> Pair<'static, String> {
    Pair(value, 2)
}

fn needs<'a, T: 'a>(_: T) -> &'static str {
    "outlives"
}

fn implied<'a, T>(_: &Entry<'a, T>, value: T) -> &'static str {
    needs::<'a, T>(value)
}

fn main() {
    let map = Map(vec!["one".to_owned()]);
    let entry = map::first(&map);
    println!("{}", implied(&entry, "zero".to_owned()));
    println!("{}", read(entry));
    let other = "two".to_owned();
    println!("{} {}", literal(&other).value, tuple(&other).1);
}
