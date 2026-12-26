// What a box owns moves out of it with its borrows, which last as long as
// the moved value is used and no longer.

struct Link<'a> {
    word: &'a str,
    next: Option<Box<Link<'a>>>,
}

fn joined(mut link: Link) -> String {
    let mut all = String::from(link.word);
    while let Some(next) = link.next {
        link = *next;
        all.push_str(link.word);
    }
    all
}

fn main() {
    let mut words = vec![String::from("a"), String::from("b")];
    let link = Link { word: &words[1], next: None };
    let link = Link { word: &words[0], next: Some(Box::new(link)) };
    println!("{}", joined(link));
    words.push(String::from("c"));

    let mut count = 1;
    let boxed = Box::new(&mut count);
    let inner = *boxed;
    *inner += 1;
    count += 1;
    println!("{count} {}", words.len());

    let boxed = Box::new((&words, 2));
    let (all, by) = *boxed;
    println!("{}", all.len() * by);
    drop(words);
}
