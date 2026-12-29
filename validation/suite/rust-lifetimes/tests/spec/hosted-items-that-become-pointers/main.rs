// A pointer or an object made of a function says no more about lifetimes
// than the function does. What the signature implies (`&'a &'b ()` makes `'b`
// outlive `'a`) has to hold of the lifetimes that the pointer has instead, and
// so do the clauses of associated types that the signature applies, for every
// lifetime of the function's own. Where the signature writes a lifetime inside
// an associated type, the pointer has the lifetime that the type's value names.

trait Family {
    type Text<'a>;
    type Pair<'a, 'b: 'a>;
}

impl Family for u8 {
    type Text<'a> = &'a str;
    type Pair<'a, 'b: 'a> = ();
}

fn shorter<'a, 'b>(_: &'a &'b (), text: &'b str) -> &'a str {
    text
}

fn paired<'a, 'b, F: Family>(_: F::Pair<'a, 'b>, text: &'b str) -> &'a str {
    text
}

fn same<'a, F: Family>(text: F::Text<'a>) -> F::Text<'a> {
    text
}

fn also<'a, F: Family>(text: F::Text<'a>) -> F::Text<'a> {
    text
}

fn call<'a, 'b>(f: impl Fn((), &'a str) -> &'b str, text: &'a str) -> &'b str {
    f((), text)
}

#[cfg(implied)]
fn wrong<'a>(text: &'a str) -> &'static str {
    let f: fn(_, &'a str) -> &'static str = shorter;
    f(&&(), text)
}

#[cfg(own_clause)]
fn wrong<'a>(text: &'a str) -> &'static str {
    let f: fn((), &'a str) -> &'static str = paired::<u8>;
    f((), text)
}

#[cfg(own_clause_called)]
fn wrong(text: &str) -> &'static str {
    call(paired::<u8>, text)
}

#[cfg(named)]
fn wrong<'a>(text: &'a str) -> &'static str {
    let f: fn(&'a str) -> &'static str = same::<u8>;
    f(text)
}

#[cfg(inferred)]
fn wrong(text: &str) -> &'static str {
    (same::<u8> as fn(_) -> _)(text)
}

#[cfg(joined)]
fn wrong(text: &str) -> &'static str {
    let f = if text.is_empty() {
        same::<u8>
    } else {
        also::<u8>
    };
    f(text)
}

#[cfg(listed)]
fn wrong(text: &str) -> &'static str {
    let all = [same::<u8>, also::<u8>];
    all[1](text)
}

#[cfg(as_object)]
fn wrong<'a>(text: &'a str) -> &'static str {
    let f: Box<dyn Fn(&'a str) -> &'static str> = Box::new(same::<u8>);
    f(text)
}

fn through<'a>(text: &'a str) -> [&'a str; 6] {
    let implied: fn(_, &'a str) -> &'a str = shorter;
    let named: fn(&'a str) -> &'a str = same::<u8>;
    let joined = match text.len() {
        0 => same::<u8>,
        _ => also::<u8>,
    };
    let listed = [same::<u8>, also::<u8>];
    let object: Box<dyn Fn(&'a str) -> &'a str> = Box::new(same::<u8>);
    [
        implied(&&(), text),
        named(text),
        (same::<u8> as fn(_) -> _)(text),
        joined(text),
        listed[1](text),
        object(text),
    ]
}

fn main() {
    let text = String::from("text");
    println!("{:?}", through(&text));
    println!("{}", call(|(), text| text, &text));
    println!("{}", paired::<u8>((), &text));
}
