//! `Label` leaves out its lifetime without a trace: an associated constant's
//! type has to write `Label<'_>` or `Label<'static>`.
struct Label<'a>(&'a str);

trait Unit {
    const SHORT: Label;
}

struct Celsius;

impl Unit for Celsius {
    const SHORT: Label<'static> = Label("°C");
}

fn main() {
    println!("{}", Celsius::SHORT.0);
}
