// `Tag<<&'a &'b () as Forget>::Out>` is `Tag<()>`. Whoever uses an
// implementation for it proves nothing of `&'a &'b ()`, so the header does not
// imply `'b: 'a` either. A header whose types still name the reference does.

struct Tag<T>(T);

trait Forget {
    type Out;
}
impl<T> Forget for T {
    type Out = ();
}

trait Keep {
    type Out;
}
impl<T> Keep for T {
    type Out = T;
}

trait Nested<'a, 'b> {
    type Out;
}

trait NestedIn<'a, 'b, X> {
    type Out;
}

#[cfg(in_self)]
impl<'a, 'b> Nested<'a, 'b> for Tag<<&'a &'b () as Forget>::Out> {
    type Out = &'a &'b ();
}

#[cfg(in_an_argument)]
impl<'a, 'b> NestedIn<'a, 'b, <&'a &'b () as Forget>::Out> for u8 {
    type Out = &'a &'b ();
}

impl<'a, 'b> Nested<'a, 'b> for Tag<<&'a &'b str as Keep>::Out> {
    type Out = &'a &'b str;
}

impl<'a, 'b> NestedIn<'a, 'b, <&'a &'b str as Keep>::Out> for u8 {
    type Out = &'a &'b str;
}

fn same<'a, 'b>(tag: Tag<&'a &'b str>) -> <Tag<&'a &'b str> as Nested<'a, 'b>>::Out {
    tag.0
}

fn also<'a, 'b>(text: &'a &'b str) -> <u8 as NestedIn<'a, 'b, &'a &'b str>>::Out {
    text
}

fn main() {
    let text = String::from("text");
    println!("{} {}", same(Tag(&&text[..])), also(&&text[1..]));
    let _: <Tag<()> as Forget>::Out = Tag(<u8 as Forget>::Out::default()).0;
}
