//! The attributes of a macro invocation are read before it expands, and
//! nothing after it has them: a value there must be a literal, also of
//! `doc` (since Rust 1.101). On what a macro defines, `doc = concat!(..)`
//! expands as it does on any item.

#![allow(unused_doc_comments, unused_attributes)]

macro_rules! define {
    ($text:expr, $name:ident) => {
        #[doc = $text]
        fn $name() -> &'static str {
            stringify!($name)
        }
    };
}

#[doc = "A literal."]
define!(concat!("a", "b"), first);

macro_rules! documented {
    ($text:expr) => {
        #[doc = $text]
        define!("second", second);
    };
}

documented!("A captured literal.");

#[cfg(captured)]
documented!(concat!("a", "b"));

#[cfg(item)]
#[doc = concat!("a", "b")]
define!("third", third);

trait Named {
    #[cfg(member)]
    #[doc = concat!("a", "b")]
    define!("fourth", fourth);
}

impl Named for u8 {}

fn main() {
    fn named(_: impl Named) {}
    named(1u8);
    println!("{} {}", first(), second());
    #[cfg(statement)]
    {
        #[doc = concat!("a", "b")]
        define! { "fifth", fifth }
    }
    #[cfg(deprecation)]
    {
        #[deprecated = concat!("a", "b")]
        define!("sixth", sixth);
    }
}
