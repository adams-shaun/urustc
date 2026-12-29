fn bad(local: &str) -> usize {
    let v = [local, "static"].into_iter().collect::<Vec<&'static str>>();
    v.len()
}

fn main() {
    let s = String::from("abc");
    println!("{}", bad(&s));
}
