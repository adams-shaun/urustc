//! No option names the crates of this program. The folders of `-L` have them.
#[macro_use]
extern crate measure;

macro_rules! uses {
    ($name:ident as $alias:ident) => {
        extern crate $name as $alias;
    };
}

// Expansion finds out that this one is needed.
uses!(report as shown);

fn main() {
    let rod = measure::Rod(4);
    println!("{} or {}", shown::describe(&rod), feet!(rod.0));
    {
        extern crate report;
        println!("{}", report::describe(&measure::Rod(1)));
    }
}
