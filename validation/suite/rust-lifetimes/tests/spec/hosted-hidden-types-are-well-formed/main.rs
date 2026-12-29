// A caller takes the type behind `impl Lengthen<'a, 'b>` for well formed. A
// body that returns `None` as an `Option<&'b &'a ()>` states that type nowhere,
// so its result has to be required to be well formed: `'a` has to outlive `'b`.

trait Lengthen<'a, 'b> {
    fn lengthen(self, text: &'a str) -> &'b str;
}

impl<'a, 'b> Lengthen<'a, 'b> for Option<&'b &'a ()> {
    fn lengthen(self, text: &'a str) -> &'b str {
        text
    }
}

trait Make {
    fn make<'a, 'b>(&self, given: &'b &'a ()) -> impl Lengthen<'a, 'b>;
}

impl Make for u8 {
    fn make<'a, 'b>(&self, _: &'b &'a ()) -> impl Lengthen<'a, 'b> {
        None
    }
}

#[cfg(written_holes)]
fn wrong<'a, 'b>() -> impl Lengthen<'a, 'b> {
    None::<&'_ &'_ ()>
}

#[cfg(inferred)]
fn wrong<'a, 'b>() -> impl Lengthen<'a, 'b> {
    None
}

#[cfg(in_a_list)]
fn wrong<'a, 'b>() -> Vec<impl Lengthen<'a, 'b>> {
    vec![None]
}

#[cfg(in_a_trait)]
fn wrong() {
    trait Any {
        fn any<'a, 'b>(&self) -> impl Lengthen<'a, 'b>;
    }
    impl Any for u8 {
        fn any<'a, 'b>(&self) -> impl Lengthen<'a, 'b> {
            None
        }
    }
}

#[cfg(by_default)]
fn wrong() {
    trait Any {
        fn any<'a, 'b>(&self) -> impl Lengthen<'a, 'b> {
            None
        }
    }
}

#[cfg(awaited)]
async fn wrong<'a, 'b>() -> impl Lengthen<'a, 'b> {
    None
}

#[cfg(outlives_only)]
fn wrong<'a, 'b: 'a>() -> impl Lengthen<'a, 'b> {
    None
}

fn clause<'a: 'b, 'b>() -> impl Lengthen<'a, 'b> {
    None
}

fn one<'a>() -> (usize, impl Lengthen<'a, 'a>) {
    (1, None)
}

fn implied<'a, 'b>(_: &'b &'a ()) -> impl Lengthen<'a, 'b> {
    None
}

fn main() {
    let text = String::from("text");
    println!("{}", clause().lengthen(&text));
    println!("{}", one().1.lengthen(&text));
    println!("{}", implied(&&()).lengthen(&text));
    println!("{}", 1u8.make(&&()).lengthen(&text));
}
