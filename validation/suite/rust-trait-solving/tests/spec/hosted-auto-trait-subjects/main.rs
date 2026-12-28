// A crate implements another crate's auto trait for its own structs,
// enums and unions only. An object has the auto traits its type names.
use std::marker::PhantomPinned;
use std::pin::Pin;

trait Task {
    fn run(&mut self) -> u32;
}

// The raw pointer alone would keep this from being `Send`.
struct Owned<T: ?Sized>(*mut T);

unsafe impl<T: ?Sized + Send> Send for Owned<T> {}

impl<T: ?Sized> Drop for Owned<T> {
    fn drop(&mut self) {
        drop(unsafe { Box::from_raw(self.0) });
    }
}

impl<T: ?Sized + Task> Task for Owned<T> {
    fn run(&mut self) -> u32 {
        unsafe { (*self.0).run() }
    }
}

struct Count(u32);

impl Task for Count {
    fn run(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

// Declared movable whatever its marker says.
struct Moves(u32, PhantomPinned);

impl Unpin for Moves {}

fn send<T: Send + 'static>(value: T) -> T {
    value
}

fn main() {
    let mut task: Owned<dyn Task + Send> = Owned(Box::into_raw(Box::new(Count(6))));
    let total = send(move || task.run() + task.run())();
    let mut moves = Moves(3, PhantomPinned);
    Pin::new(&mut moves).get_mut().0 += total;
    println!("{total} {}", moves.0);
}
