// What a call says of an earlier value is known to the statements after it:
// `extend` decides that the parts are `String`s, so `&parts[0]` is a `&str`.
fn show(text: &str) {
    println!("{text}");
}

fn main() {
    let first = "one";
    let mut parts = vec![];
    parts.push(first.into());
    #[cfg(not(other_item))]
    parts.extend(vec![String::from("two")]);
    #[cfg(other_item)]
    parts.extend(vec![Some(String::from("two"))]);
    show(&parts[0]);
    for part in &parts {
        show(part);
    }

    let mut rest = Vec::new();
    rest.extend(parts.drain(1..));
    let last = &rest[0];
    show(last);
}
