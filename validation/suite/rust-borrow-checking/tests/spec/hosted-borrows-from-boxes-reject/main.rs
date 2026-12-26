// `first` was read out of the box and still borrows `counts`.

fn main() {
    let mut counts = vec![1, 2];
    let boxed = Box::new(&counts[0]);
    let first = *boxed;
    counts.push(3);
    println!("{first}");
}
