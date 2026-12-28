// The compiler looks for `renamed/inner.rs` and the text by the files' own
// paths, and calls the files what the options say.
#[path = "renamed/inner.rs"]
mod inner;

fn main() {
    println!("{} {}", file!(), std::panic::Location::caller());
    println!("{} {}", inner::FILE, inner::TEXT.trim());
    println!("{} {}", library::FILE, library::location(1));
    let word = std::env::args().nth(1).unwrap_or_default();
    library::check(word.as_str(), "equal");
    let digits = [1, 2, 3];
    println!("{}", digits[word.len()]);
}
