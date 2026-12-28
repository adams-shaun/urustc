//! Collections with an allocator of their own: each gives its memory back to
//! the allocator it came from, with the layout it asked for.

use std::alloc::{AllocError, Allocator, Global, Layout, System};
use std::cell::{Cell, RefCell};
use std::ptr::NonNull;

/// Counts what is live, and hands everything on.
#[derive(Default)]
struct Counting {
    calls: Cell<usize>,
    live: Cell<usize>,
}

unsafe impl Allocator for Counting {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let memory = Global.allocate(layout)?;
        self.calls.set(self.calls.get() + 1);
        self.live.set(self.live.get() + layout.size());
        Ok(memory)
    }

    unsafe fn deallocate(&self, memory: NonNull<u8>, layout: Layout) {
        self.live.set(self.live.get() - layout.size());
        unsafe { Global.deallocate(memory, layout) }
    }
}

/// Takes from one buffer and refuses when it is used up.
struct Arena {
    buffer: RefCell<[u64; 16]>,
    used: Cell<usize>,
}

unsafe impl Allocator for Arena {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let words = layout.size().div_ceil(8);
        let start = self.used.get();
        if layout.align() > 8 || start + words > 16 {
            return Err(AllocError);
        }
        self.used.set(start + words);
        let memory = unsafe { self.buffer.as_ptr().cast::<u64>().add(start) };
        let memory = NonNull::new(memory.cast::<u8>()).ok_or(AllocError)?;
        Ok(NonNull::slice_from_raw_parts(memory, layout.size()))
    }

    unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {}
}

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Shape {
    fn sides(&self) -> usize;
}

impl Shape for [u8; 3] {
    fn sides(&self) -> usize {
        self.len()
    }
}

fn main() {
    let counting = Counting::default();
    {
        let mut values = Vec::with_capacity_in(2, &counting);
        values.extend([1u32, 2]);
        println!("{} {}", counting.calls.get(), counting.live.get());
        values.reserve_exact(4);
        println!("{:?} {}", values, counting.live.get());

        let boxed = Box::new_in(Loud("boxed"), &counting);
        let slice: Box<[u32], _> = values.into_boxed_slice();
        println!("{} {} {}", boxed.0, slice.len(), counting.live.get() > 0);

        // An unsized box keeps its allocator, and so does its raw form.
        let shape: Box<dyn Shape, &Counting> = Box::new_in([7u8; 3], &counting);
        let (raw, allocator) = Box::into_raw_with_allocator(shape);
        let shape = unsafe { Box::from_raw_in(raw, allocator) };
        println!("{}", shape.sides());
    }
    println!("{} live", counting.live.get());

    let arena = Arena {
        buffer: RefCell::new([0; 16]),
        used: Cell::new(0),
    };
    let mut words = Vec::new_in(&arena);
    words.extend_from_slice(&[1u64, 2, 3]);
    let refused = words.try_reserve_exact(100).is_err();
    println!("{:?} {}", words, refused);
    let boxed = Box::new_in(4u64, &arena);
    println!("{} {}", *boxed + words[2], arena.used.get());

    let system: Vec<u8, System> =
        b"system"
            .iter()
            .copied()
            .fold(Vec::new_in(System), |mut all, byte| {
                all.push(byte);
                all
            });
    println!("{}", String::from_utf8_lossy(&system));
}
