// A block's locals end before anything takes its value, so a value that
// borrows one is an error although a wildcard never reads it.

use std::fmt::Display;

struct Note<'a>(&'a str);

impl Drop for Note<'_> {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn length(text: &str) -> usize {
    let _ = {
        let copy = text.to_owned();
        let _ = &copy;
        copy.len()
    };
    let _ = {
        let first = Note(text);
        println!("made {}", first.0);
        first
    };
    // The cast's own lifetime ends with the statement.
    let mut count = text.len();
    {
        let shown = &mut count;
        *shown += 1;
        Box::new(shown) as Box<dyn Display + '_>
    };
    count += 1;
    match {
        let copy = text.to_owned();
        copy.len()
    } {
        _ => count,
    }
}

#[cfg(wildcard)]
fn wildcard() {
    let _ = {
        let local = 3;
        &local
    };
}

#[cfg(assigned)]
fn assigned() {
    _ = {
        let local = String::from("a");
        local.as_str()
    };
}

#[cfg(matched)]
fn matched() {
    match {
        let local = 3;
        Some(&local)
    } {
        _ => {}
    }
}

#[cfg(condition)]
fn condition() {
    if let _ = {
        let mut local = 3;
        &mut local
    } {}
}

#[cfg(discarded_object)]
fn discarded_object() {
    {
        let local = 3;
        Box::new(&local) as Box<dyn Display + '_>
    };
}

fn main() {
    println!("{}", length("four"));
}
