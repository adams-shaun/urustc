//! Associated types of an object that a supertrait's bound gives a value.
//! Two bounds may give one the same value; a value that names `Self` is not
//! known of an object, whose type has to state it.

trait Unit {
    type Of;
}

impl<T: ?Sized> Unit for T {
    type Of = i32;
}

trait Gauge {
    type Reading;
    fn read(&self) -> Self::Reading;
}

trait Labelled: Gauge<Reading = <Self as Unit>::Of> + Gauge<Reading = i32> {
    type Label;
    fn label(&self) -> Self::Label;
}

trait Plain: Gauge<Reading = <Self as Unit>::Of> {}

impl Gauge for u32 {
    type Reading = i32;
    fn read(&self) -> i32 {
        *self as i32 + 1
    }
}

impl Labelled for u32 {
    type Label = char;
    fn label(&self) -> char {
        char::from_digit(*self, 10).unwrap_or('?')
    }
}

impl Plain for u32 {}

trait Holds<'a> {
    fn held(&self) -> &'a str;
}

trait Names<'a>: Holds<'a> {}

impl<'a> Holds<'a> for &'a str {
    fn held(&self) -> &'a str {
        self
    }
}

impl<'a> Names<'a> for &'a str {}

fn above<'o, 'a>(names: &'o dyn Names<'a>) -> &'o dyn Holds<'a> {
    names
}

#[cfg(longer)]
fn longer<'o, 'a, 'b>(names: &'o dyn Names<'a>) -> &'o dyn Holds<'b> {
    names
}

fn main() {
    let known: Box<dyn Labelled<Label = char>> = Box::new(2u32);
    let stated: Box<dyn Labelled<Label = char, Reading = i32>> = Box::new(3u32);
    let plain: &dyn Plain<Reading = i32> = &4u32;
    let gauge: &dyn Gauge<Reading = i32> = &5u32;
    #[cfg(unstated)]
    let _: &dyn Plain = &4u32;
    println!(
        "{} {} {} {}",
        known.read(),
        stated.read(),
        plain.read(),
        gauge.read()
    );
    println!("{}{}", known.label(), stated.label());
    let held;
    {
        let text = "here";
        held = above(&text).held();
    }
    println!("{held}");
}
