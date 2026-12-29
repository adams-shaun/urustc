// The library's `Drop` may be implemented and named in a clause, but its method
// is not called or taken as a value, whatever type it is for: the value would be
// destroyed again at the end of its scope. `drop` of the prelude and methods of
// the same name in other traits are ordinary functions.

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Release {
    fn drop(&mut self);
}

struct Pool(u32);

impl Release for Pool {
    fn drop(&mut self) {
        println!("release {}", self.0);
        self.0 = 0;
    }
}

fn end<T>(value: T) {
    drop(value);
}

#[cfg(by_path)]
fn wrong() {
    let mut list = vec![1u8];
    Drop::drop(&mut list);
}

#[cfg(by_method)]
fn wrong() {
    let mut list = vec![String::from("twice")];
    list.drop();
}

#[cfg(through_a_box)]
fn wrong() {
    let mut loud = Box::new(Loud("twice"));
    <Box<Loud> as Drop>::drop(&mut loud);
}

#[cfg(as_a_value)]
fn wrong() {
    let run: fn(&mut Vec<String>) = <Vec<String> as Drop>::drop;
    run(&mut Vec::new());
}

#[cfg(of_a_parameter)]
#[allow(drop_bounds)]
fn wrong_for<T: Drop>(mut value: T) {
    value.drop();
}

fn main() {
    end(Loud("first"));
    let mut pool = Pool(2);
    pool.drop();
    Release::drop(&mut pool);
    let _last = Loud("last");
    #[cfg(any(by_path, by_method, through_a_box, as_a_value))]
    wrong();
    #[cfg(of_a_parameter)]
    wrong_for(Loud("twice"));
}
