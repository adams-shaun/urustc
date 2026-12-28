//! `cargo check` makes no program, and still evaluates the constants and
//! statics. The assertion in `Table` belongs to its instances, which
//! only a program has.
struct Table<const N: usize>;

impl<const N: usize> Table<N> {
    const FITS: () = assert!(N >= 4);

    fn open() -> usize {
        Self::FITS;
        N
    }
}

fn size<const N: usize>() -> usize {
    Table::<N>::open()
}

const WORDS: [&str; 3] = ["low", "mid", "high"];
static LONGEST: usize = longest(WORDS);

const fn longest(words: [&str; 3]) -> usize {
    let (mut at, mut longest) = (0, 0);
    while at < words.len() {
        let length = words[at].len();
        longest = if length > longest { length } else { longest };
        at += 1;
    }
    longest
}

#[cfg(narrow)]
const _: () = assert!(LONGEST_ALLOWED >= longest(WORDS), "a word is too long");
#[cfg(narrow)]
const LONGEST_ALLOWED: usize = 3;

fn main() {
    println!("{LONGEST} {}", size::<2>());
}
