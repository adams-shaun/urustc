//! Later assignments decide the type of a pattern that has neither a type
//! nor an initializer. It must be well formed like any written type: only
//! the last field of a tuple may lack a size, and no element of an array
//! may (since Rust 1.101).

struct Tail<T: ?Sized>(T);
struct Copied<'a, T: Copy + ?Sized>(&'a T);

fn main() {
    // Each of these types is well formed: `(str,)`, `Tail<str>`, `str`.
    let (ref field,);
    let Tail(ref tail);
    let ref text;
    field = "field";
    tail = "tail";
    text = "text";
    println!("{field} {tail} {text}");

    let (ref number, second);
    let Copied(copied);
    number = &7u8;
    second = 'x';
    copied = &[1u8, 2];
    println!("{number} {second} {copied:?}");

    #[cfg(tuple)]
    {
        let (ref first, second);
        first = "first";
        second = 1;
    }
    #[cfg(array)]
    {
        let [ref element, _];
        element = "element";
    }
    #[cfg(nested)]
    {
        let [Tail(ref inner)];
        inner = "inner";
    }
    #[cfg(annotated)]
    {
        let (ref first, second): (_, u8);
        first = "first";
        second = 1;
    }
    #[cfg(bound)]
    {
        let Copied(inner);
        inner = "str is not Copy";
    }
}
