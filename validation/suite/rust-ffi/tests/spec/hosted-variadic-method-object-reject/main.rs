//! A trait with a variadic method has no objects: a function pointer made
//! from the method could not pass its arguments on.
struct Log(u32);

trait Sink {
    fn level(&self) -> u32;
    unsafe extern "C" fn write(&self, count: i32, _: ...) -> u32 {
        self.level() + count as u32
    }
}

impl Sink for Log {
    fn level(&self) -> u32 {
        self.0
    }
}

fn main() {
    let sink: &dyn Sink = &Log(1);
    println!("{}", sink.level());
}
