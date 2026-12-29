// `Copy` may hold at some lifetimes only: by an impl for one of them, or by a
// clause about an associated type. A copy then needs its value's lifetimes to
// be those, wherever it is made.

#[derive(Debug)]
struct Mark<'a>(&'a str);

impl Clone for Mark<'static> {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for Mark<'static> {}

fn by_impl() {
    let marks = (Mark("one"), Some(Mark("two")));
    let (first, _) = marks;
    match marks.1 {
        Some(second) => println!("{first:?} {second:?}"),
        None => {}
    }
    for mark in [marks.0; 2] {
        print!("{mark:?} ");
    }
    println!("{marks:?}");
}

// A value that is only borrowed may have any lifetime.
fn borrowed(text: &str) -> String {
    let marks = [(Mark(text), 1)];
    let [(ref mark, _)] = marks;
    let shown = format!("{mark:?}");
    for (mark, count) in &marks {
        print!("{mark:?} {count} ");
    }
    shown + marks[0].0.0
}

trait Serve<Request> {
    type Answer;
    fn serve(&self, request: Request) -> Self::Answer;
}

struct Echo;

impl<'a> Serve<&'a str> for Echo {
    type Answer = &'a str;
    fn serve(&self, request: &'a str) -> &'a str {
        request
    }
}

fn twice<T: Copy>(value: T) -> [T; 2] {
    [value; 2]
}

fn at_static<S>(server: &S) -> [<S as Serve<&'static str>>::Answer; 4]
where
    S: for<'a> Serve<&'a str>,
    <S as Serve<&'static str>>::Answer: Copy,
{
    let answer = server.serve("static");
    let again = move || answer;
    let [one, two] = twice(answer);
    [one, two, again(), again()]
}

fn at_one<'a, S>(server: &S, request: &'a str) -> Vec<<S as Serve<&'a str>>::Answer>
where
    S: for<'x> Serve<&'x str>,
    <S as Serve<&'a str>>::Answer: Clone,
{
    let answer = server.serve(request);
    vec![answer.clone(), answer]
}

fn at_all<S>(server: &S, request: &str) -> usize
where
    S: for<'a> Serve<&'a str>,
    for<'a> <S as Serve<&'a str>>::Answer: Copy + AsRef<str>,
{
    let answer = server.serve(request);
    let (one, two) = (answer, answer);
    one.as_ref().len() + two.as_ref().len()
}

#[cfg(name)]
fn wrong(text: &str) {
    match Mark(text) {
        mark => println!("{mark:?}"),
    }
}

#[cfg(part)]
fn wrong(text: &str) {
    let (mark, _) = (Mark(text), 1);
    println!("{mark:?}");
}

#[cfg(loop_name)]
fn wrong(text: &str) {
    for mark in [Mark(text)] {
        println!("{mark:?}");
    }
}

#[cfg(repeated)]
fn wrong(text: &str) {
    println!("{:?}", [Mark(text); 2]);
}

#[cfg(by_clause)]
fn wrong<S>(server: &S)
where
    S: for<'a> Serve<&'a str>,
    <S as Serve<&'static str>>::Answer: Copy,
{
    let text = String::from("local");
    let answer = server.serve(&text);
    let _pair = (answer, answer);
}

#[cfg(captured)]
fn wrong<S>(server: &S)
where
    S: for<'a> Serve<&'a str>,
    <S as Serve<&'static str>>::Answer: Copy,
{
    let text = String::from("local");
    let answer = server.serve(&text);
    let again = move || answer;
    drop((again(), again()));
}

#[cfg(other_clause)]
fn wrong<'a, 'b, S>(server: &S, request: &'b str) -> <S as Serve<&'b str>>::Answer
where
    S: for<'x> Serve<&'x str>,
    <S as Serve<&'a str>>::Answer: Clone,
{
    server.serve(request).clone()
}

#[cfg(by_call)]
fn wrong<S>(server: &S)
where
    S: for<'a> Serve<&'a str>,
    <S as Serve<&'static str>>::Answer: Copy,
{
    let text = String::from("local");
    twice(server.serve(&text));
}

fn main() {
    by_impl();
    println!("{}", borrowed(&String::from("three")));
    println!("{:?}", at_static(&Echo));
    println!("{:?}", at_one(&Echo, &String::from("one")));
    println!("{}", at_all(&Echo, &String::from("all")));
}
