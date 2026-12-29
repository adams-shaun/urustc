pub fn numbers() -> impl IntoIterator<IntoIter: Iterator> {
    println!("numbers");
    [1]
}

pub fn steps() -> impl Iterator<Item = u8> {
    1..2
}
