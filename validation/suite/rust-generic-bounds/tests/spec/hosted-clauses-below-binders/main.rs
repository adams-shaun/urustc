//! A bound with a binder is met by an implementation whose clause has a binder
//! of its own. The two lifetimes stay apart, and a parameter that only the
//! clause's result names may borrow for the outer one, never for the inner.

/// `pick` keeps what it is given for `'kept`.
trait Picks<'kept> {
    fn pick<'now>(&self, now: &'now str, kept: &'kept str) -> &'kept str;
}

impl<'kept, F> Picks<'kept> for F
where
    F: for<'now> Fn(&'now str, &'kept str) -> &'kept str,
{
    fn pick<'now>(&self, now: &'now str, kept: &'kept str) -> &'kept str {
        self(now, kept)
    }
}

fn longest<'text, F: for<'kept> Picks<'kept>>(picks: F, text: &'text str) -> &'text str {
    let mut best = "";
    for word in text.split(' ') {
        let now = word.to_uppercase();
        best = if word.len() > best.len() {
            picks.pick(&now, word)
        } else {
            best
        };
    }
    best
}

fn kept<'kept>(_: &str, kept: &'kept str) -> &'kept str {
    kept
}

#[cfg(first)]
fn now<'now>(now: &'now str, _: &str) -> &'now str {
    now
}

/// `T` is what follows the text that the parser took.
trait Parser<'text> {
    type Output;
    fn parse(&self, text: &'text str) -> Self::Output;
}

impl<'text, F, T> Parser<'text> for F
where
    F: Fn(&'text str) -> (usize, T),
{
    type Output = T;
    fn parse(&self, text: &'text str) -> T {
        self(text).1
    }
}

trait Shown {
    fn show(&self, text: String) -> String;
}

struct Parsed<P>(P);

impl<P> Shown for Parsed<P>
where
    P: for<'text> Parser<'text>,
    for<'text> <P as Parser<'text>>::Output: AsRef<str>,
{
    fn show(&self, text: String) -> String {
        self.0.parse(&text).as_ref().to_owned()
    }
}

fn after_colon(text: &str) -> (usize, &str) {
    let at = text.find(':').map_or(0, |at| at + 1);
    (at, &text[at..])
}

/// One `'one` serves every `'each`.
trait Joins<'each, 'one> {}
struct Any;
impl<'each, 'one> Joins<'each, 'one> for Any {}
#[cfg(every_other)]
struct Same;
#[cfg(every_other)]
impl<'each> Joins<'each, 'each> for Same {}

trait Joined {
    fn joined(&self) -> &'static str {
        "joined"
    }
}
impl<'one, T> Joined for (T,) where T: for<'each> Joins<'each, 'one> {}

/// One `R` is the result for every `'each`.
trait Counts {
    fn count(&self) -> usize;
}
impl<F, R> Counts for F
where
    F: for<'each> Fn(&'each str) -> R,
{
    fn count(&self) -> usize {
        std::mem::size_of::<R>()
    }
}

fn length(text: &str) -> u32 {
    text.len() as u32
}

#[cfg(one_result)]
fn whole(text: &str) -> &str {
    text
}

fn joined(of: impl Joined) {
    println!("{}", of.joined());
}

fn counted(of: impl Counts) {
    println!("{}", of.count());
}

fn main() {
    println!("{}", longest(kept, "one borrow outlives another"));
    #[cfg(first)]
    println!("{}", longest(now, "one borrow outlives another"));
    println!("{}", Parsed(after_colon).show(String::from("key: value")));
    joined((Any,));
    #[cfg(every_other)]
    joined((Same,));
    counted(length);
    #[cfg(one_result)]
    counted(whole);
}
