// A body in Rust would need a convention to find its arguments by.
unsafe extern "custom" fn double() {}

fn main() {
    println!("{}", double as *const () as usize != 0);
}
