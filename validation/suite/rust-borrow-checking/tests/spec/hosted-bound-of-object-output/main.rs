// The output of a trait object is written with the lifetime of the trait's
// reference. What the trait says of it, `Output: 'a`, is known of the object.
use std::cell::Cell;

trait Visit<'a> {
    type Output: 'a;
    fn wide(&self) -> Option<&dyn Wide<'a, Output = Self::Output>>;
}

trait Wide<'a> {
    #[cfg(not(static_output))]
    type Output: 'a;
    #[cfg(static_output)]
    type Output: 'static;
    fn read(&self) -> Self::Output;
}

fn read<'a, W: Wide<'a> + ?Sized>(wide: &W) -> W::Output {
    wide.read()
}

fn visit<'a, V: Visit<'a>>(visitor: &V) -> Option<V::Output> {
    let wide = visitor.wide()?;
    Some(read(wide))
}

fn both<'x, 'y, V: Visit<'x>>(_: &V, seen: Cell<&'y str>) -> &'y str
where
    V::Output: 'y,
{
    seen.get()
}

#[cfg(not(unrelated))]
fn shorter<'a: 'b, 'b, V: Visit<'a>>(visitor: &V, seen: Cell<&'b str>) -> &'b str {
    both(visitor, seen)
}

#[cfg(unrelated)]
fn shorter<'a, 'b, V: Visit<'a>>(visitor: &V, seen: Cell<&'b str>) -> &'b str {
    both(visitor, seen)
}

struct Reader<'a>(&'a str);

impl<'a> Visit<'a> for Reader<'a> {
    type Output = &'a str;
    fn wide(&self) -> Option<&dyn Wide<'a, Output = &'a str>> {
        Some(self)
    }
}

impl<'a> Wide<'a> for Reader<'a> {
    type Output = &'a str;
    fn read(&self) -> &'a str {
        self.0
    }
}

fn main() {
    let text = String::from("operators");
    let output = {
        let reader = Reader(&text);
        visit(&reader)
    };
    println!("{output:?}");
    println!("{}", shorter(&Reader("long"), Cell::new(&text)));
}
