// The target of `value as _` has lifetimes of its own, which the operand's
// decide: also when the cast makes another type of it.
trait Text<'a> {
    fn text(&self) -> &'a str;
}

struct Line<'a>(&'a str);

impl<'a> Text<'a> for Line<'a> {
    fn text(&self) -> &'a str {
        self.0
    }
}

fn object<'x, 'a>(line: &'x Line<'a>) -> &'x (dyn Text<'a> + 'a) {
    line as _
}

fn boxed<'a>(line: Line<'a>) -> Box<dyn Text<'a> + 'a> {
    Box::new(line) as _
}

fn elements<'x, 'a>(lines: &'x [&'a str; 2]) -> *const &'a str {
    lines as _
}

#[cfg(argument)]
fn wrong<'x, 'a, 'b>(line: &'x Line<'a>) -> &'x (dyn Text<'b> + 'x) {
    line as _
}

#[cfg(bound)]
fn wrong<'a, T: Text<'a>>(text: *const T) -> *const (dyn Text<'a> + 'static) {
    text as _
}

#[cfg(boxed)]
fn wrong<'a>(line: Line<'a>) -> Box<dyn Text<'a> + 'static> {
    Box::new(line) as _
}

#[cfg(elements)]
fn wrong<'x, 'a>(lines: &'x [&'a str; 2]) -> *const &'static str {
    lines as _
}

fn main() {
    let text = String::from("borrowed");
    let line = Line(&text);
    println!("{}", object(&line).text());
    println!("{}", boxed(line).text());
    println!("{}", unsafe { *elements(&[&text[..4], "x"]) });
}
