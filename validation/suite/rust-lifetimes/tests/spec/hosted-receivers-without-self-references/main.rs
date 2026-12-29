// The lifetime that a method's result elides is that of the receiver's
// reference to `Self`. A typed receiver without one gives none, whatever it
// names, and leaves the choice to the other parameters.

use std::pin::Pin;
use std::rc::Rc;

struct Label<'a>(&'a str);

type Alias<'a> = Label<'a>;

impl<'a> Label<'a> {
    // `'a` is named, not borrowed for: the result is `text`'s.
    fn or(self: Label<'a>, text: &str) -> &str {
        if self.0.is_empty() { text } else { &text[..1] }
    }

    fn shared(self: Rc<Label<'a>>, text: &str) -> &str {
        &text[self.0.len()..]
    }

    // An alias is not the path of the type.
    fn alias(self: &Alias<'a>, text: &str) -> &str {
        &text[..self.0.len()]
    }

    fn own(self: &Label<'a>, _: &str) -> &str {
        self.0
    }

    fn pinned(self: Pin<&Self>, _: &str) -> &str {
        self.get_ref().0
    }

    fn only(self: &Rc<Self>) -> &str {
        self.0
    }

    #[cfg(from_receiver)]
    fn from_receiver(self: Rc<Label<'a>>, _text: &str) -> &str {
        self.0
    }

    #[cfg(of_alias)]
    fn of_alias(self: &Alias<'a>, _text: &str) -> &str {
        self.0
    }

    #[cfg(two_references)]
    fn two_references(self: &Rc<&Self>) -> &str {
        self.0
    }

    #[cfg(own_reference)]
    fn own_reference(self: &Label<'a>, text: &str) -> &str {
        text
    }

    #[cfg(several)]
    fn several(self: Label<'a>, one: &str, _: &str) -> &str {
        one
    }
}

trait Least {
    fn least(self: &Self, other: &u8) -> &u8;
}

// A primitive type's name is its path.
impl Least for u8 {
    fn least(self: &u8, _: &u8) -> &u8 {
        self
    }
}

fn main() {
    let text = String::from("word");
    let first = Label("").or(&text);
    let last = {
        let short = String::from("ab");
        Rc::new(Label(&short)).shared(&text)
    };
    let start = {
        let short = String::from("abc");
        Label(&short).alias(&text)
    };
    println!("{first} {last} {start}");
    let label = Rc::new(Label("label"));
    println!("{} {}", label.own("x"), Pin::new(&*label).pinned("x"));
    println!("{} {}", label.only(), 3u8.least(&4));
}
