// The type of a `"custom"` function says nothing of its arguments.
unsafe extern "custom" {
    fn double(value: u64) -> u64;
}

fn main() {
    println!("{}", double as *const () as usize != 0);
}
