// No value of `!` can be made in a constant, whether or not it is used.
const NOTHING: ! = unsafe { std::mem::zeroed() };

fn main() {
    println!("never printed");
}
