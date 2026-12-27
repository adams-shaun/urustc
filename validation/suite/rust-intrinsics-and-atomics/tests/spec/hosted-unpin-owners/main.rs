//! A box may be moved whatever it points to: the library says that itself, with
//! an `impl Unpin` for every `T`. Its fields alone would say less, since a trait
//! object is not `Unpin`. So a `&mut` of a type that holds one is exclusive.
use std::future::Ready;
use std::hint::black_box;
use std::marker::{PhantomData, PhantomPinned};
use std::rc::Rc;
use std::sync::Arc;

trait Shape {
    fn area(&self) -> u64;
}

struct Square(u64);

impl Shape for Square {
    fn area(&self) -> u64 {
        self.0 * self.0
    }
}

/// Holds objects behind every owner that the library has.
struct Scene {
    steps: u64,
    main: Box<dyn Shape>,
    shared: Rc<dyn Shape>,
    remote: Option<Arc<dyn Shape>>,
}

/// A pinned value in a box of its own does not pin the owner of the box.
struct Holder {
    steps: u64,
    held: Option<Box<(PhantomPinned, u64)>>,
}

/// `Ready<T>` is `Unpin` for every `T` too, but it holds the `T`.
struct Waiting {
    steps: u64,
    value: Ready<PhantomPinned>,
}

/// Without a box around it, the object's type decides.
struct Tagged {
    steps: u64,
    _of: PhantomData<dyn Shape>,
}

#[unsafe(no_mangle)]
#[inline(never)]
fn scene(scene: &mut Scene, out: &mut u64) -> u64 {
    scene.steps += 1;
    *out = scene.main.area() + scene.shared.area();
    *out += scene.remote.as_ref().map_or(0, |shape| shape.area());
    scene.steps
}

#[unsafe(no_mangle)]
#[inline(never)]
fn holder(holder: &mut Holder) -> u64 {
    holder.steps += 1;
    holder.held.as_ref().map_or(0, |held| held.1 + holder.steps)
}

#[unsafe(no_mangle)]
#[inline(never)]
fn waiting(waiting: &mut Waiting) -> u64 {
    waiting.steps += 1;
    let _ = black_box(&waiting.value);
    waiting.steps
}

#[unsafe(no_mangle)]
#[inline(never)]
fn tagged(tagged: &mut Tagged) -> u64 {
    tagged.steps += 1;
    tagged.steps
}

/// `out` is written between the write of `steps` and the read, and cannot be it.
#[unsafe(no_mangle)]
#[inline(never)]
fn twice(scene: &mut Scene, out: &mut u64) -> u64 {
    scene.steps = 5;
    *out = 9;
    scene.steps
}

fn main() {
    let mut one = Scene {
        steps: 0,
        main: Box::new(Square(3)),
        shared: Rc::new(Square(4)),
        remote: Some(Arc::new(Square(5))),
    };
    let mut out = 0;
    println!("{} {out}", scene(&mut one, &mut out));
    println!("{} {out}", twice(&mut one, &mut out));
    let mut kept = Holder {
        steps: 6,
        held: Some(Box::new((PhantomPinned, 30))),
    };
    println!("{}", holder(&mut kept));
    println!(
        "{}",
        waiting(&mut Waiting {
            steps: 1,
            value: std::future::ready(PhantomPinned)
        })
    );
    println!(
        "{}",
        tagged(&mut Tagged {
            steps: 2,
            _of: PhantomData
        })
    );
}
