//! Branches and array elements that are pointers to different objects meet
//! at the type of the one that the others unsize to: a marker is dropped,
//! and a subtrait upcast, whichever comes first. That value is not coerced.

use std::pin::Pin;

trait Shape {
    fn sides(&self) -> usize;
    fn grow(&mut self);
}

trait Named: Shape {
    fn name(&self) -> String;
}

struct Polygon(usize);

impl Shape for Polygon {
    fn sides(&self) -> usize {
        self.0
    }

    fn grow(&mut self) {
        self.0 += 1;
    }
}

impl Named for Polygon {
    fn name(&self) -> String {
        format!("{}-gon", self.0)
    }
}

fn boxed(first: bool, sent: Box<dyn Shape + Send>, own: Box<dyn Shape>) -> usize {
    let one = if first { sent } else { own };
    one.sides()
}

fn matched(first: bool, named: Box<dyn Named>, own: Box<dyn Shape>) -> usize {
    let one = match first {
        true => own,
        _ => named,
    };
    #[cfg(downcast)]
    one.name();
    one.sides()
}

fn listed(named: Box<dyn Named + Send>, own: Box<dyn Shape>) -> [usize; 2] {
    let both = [named, own];
    let sides = [both[0].sides(), both[1].sides()];
    let [named, _own] = both;
    let more: Box<dyn Named> = Box::new(Polygon(sides[0]));
    let again = [named, more];
    [again[0].sides(), sides[1]]
}

fn borrowed<'a>(first: bool, sent: &'a mut (dyn Shape + Send), own: &'a mut dyn Shape) {
    let one = if first { &mut *sent } else { &mut *own };
    one.grow();
    for one in [sent, own] {
        one.grow();
    }
}

/// A pointer that a method gives, whose type a projection holds.
fn pinned<'a>(
    first: bool,
    sent: &'a mut Pin<Box<dyn Shape + Send>>,
    own: Pin<&'a mut dyn Shape>,
) -> usize {
    let one = match first {
        true => sent.as_mut(),
        _ => own,
    };
    one.sides()
}

/// The lifetime of an object behind `&mut` shortens where a value is
/// coerced: the later branch is, to the type of the first.
fn shortened<'a>(
    which: usize,
    long: Pin<&'a mut (dyn Shape + 'static)>,
    short: Pin<&'a mut (dyn Shape + 'a)>,
) -> usize {
    let one = match which {
        0 => short,
        _ => long,
    };
    one.sides()
}

/// With an expected type, every branch is.
fn expected<'a>(
    which: usize,
    long: Pin<&'a mut (dyn Shape + 'static)>,
    short: Pin<&'a mut (dyn Shape + 'a)>,
) -> usize {
    let one: Pin<&mut dyn Shape> = if which == 0 { long } else { short };
    one.sides()
}

fn referenced<'a>(
    which: usize,
    long: &'a mut (dyn Shape + 'static),
    short: &'a mut (dyn Shape + 'a),
) -> &'a mut (dyn Shape + 'a) {
    if which == 0 { long } else { short }
}

#[cfg(arm_lifetime)]
fn arm<'a>(
    which: usize,
    long: Pin<&'a mut (dyn Shape + 'static)>,
    short: Pin<&'a mut (dyn Shape + 'a)>,
) {
    let _one = match which {
        0 => long,
        _ => short,
    };
}

#[cfg(loop_lifetime)]
fn broken<'a>(
    which: usize,
    long: Pin<&'a mut (dyn Shape + 'static)>,
    short: Pin<&'a mut (dyn Shape + 'a)>,
) {
    let _one = loop {
        if which == 0 {
            break long;
        }
        break short;
    };
}

#[cfg(element_lifetime)]
fn element<'a>(
    long: Pin<&'a mut (dyn Shape + 'static)>,
    short: Pin<&'a mut (dyn Shape + Send + 'a)>,
) {
    let _both = [short, long];
}

/// An `else if` is a join of its own.
#[cfg(chain_lifetime)]
fn chain<'a>(
    which: usize,
    long: Pin<&'a mut (dyn Shape + 'static)>,
    short: Pin<&'a mut (dyn Shape + 'a)>,
    other: Pin<&'a mut (dyn Shape + 'a)>,
) {
    let _one = if which == 0 {
        short
    } else if which == 1 {
        long
    } else {
        other
    };
}

fn held(shape: &mut Polygon) -> Pin<&mut Polygon> {
    Pin::new(shape)
}

fn main() {
    for first in [true, false] {
        println!(
            "{}",
            boxed(first, Box::new(Polygon(3)), Box::new(Polygon(4)))
        );
        println!(
            "{}",
            matched(first, Box::new(Polygon(3)), Box::new(Polygon(4)))
        );
        let mut sent = Polygon(5);
        let mut own = Polygon(8);
        borrowed(first, &mut sent, &mut own);
        println!("{} {}", sent.0, own.0);
        let mut sent: Pin<Box<dyn Shape + Send>> = Box::pin(Polygon(3));
        println!("{}", pinned(first, &mut sent, held(&mut Polygon(4))));
    }
    println!("{:?}", listed(Box::new(Polygon(6)), Box::new(Polygon(7))));
    for which in 0..2 {
        let (mut a, mut b) = (Polygon(3), Polygon(4));
        println!("{}", shortened(which, held(&mut a), held(&mut b)));
        println!("{}", expected(which, held(&mut a), held(&mut b)));
        println!("{}", referenced(which, &mut a, &mut b).sides());
    }
    println!("{}", Polygon(4).name());
}
