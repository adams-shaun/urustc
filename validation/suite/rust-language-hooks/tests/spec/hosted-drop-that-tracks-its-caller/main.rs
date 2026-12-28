// `Drop::drop` may be `#[track_caller]`. The compiler calls it, so every call
// has one location, the same for all of them, and not one in this file.
use std::cell::RefCell;
use std::panic::Location;

thread_local! {
    static PLACES: RefCell<Vec<&'static Location<'static>>> = const { RefCell::new(Vec::new()) };
}

struct Value(u8);

impl Drop for Value {
    #[track_caller]
    fn drop(&mut self) {
        let place = Location::caller();
        print!("{} ", self.0);
        PLACES.with(|places| places.borrow_mut().push(place));
    }
}

trait Object {
    fn number(&self) -> u8;
}

impl Object for Value {
    fn number(&self) -> u8 {
        self.0
    }
}

struct Pair {
    first: Value,
    #[allow(dead_code)]
    second: Value,
}

fn all() {
    drop(Value(1));
    let _scope = Value(2);
    drop(vec![Value(3), Value(4)]);
    let object: Box<dyn Object> = Box::new(Value(5));
    print!("({}) ", object.number());
    drop(object);
    let pair = Pair {
        first: Value(6),
        second: Value(7),
    };
    let first = pair.first;
    let mut value = Value(8);
    print!("({}) ", value.0);
    value = Value(first.0 + 3);
    print!("({}) ", value.0);
    let slice: Box<[Value]> = Box::new([Value(10), Value(11)]);
    drop(slice);
}

fn main() {
    all();
    println!();
    PLACES.with(|places| {
        let places = places.borrow();
        let same = places.iter().all(|&place| place == places[0]);
        println!("{} {same} {}", places.len(), places[0].file() == file!());
    });
}
