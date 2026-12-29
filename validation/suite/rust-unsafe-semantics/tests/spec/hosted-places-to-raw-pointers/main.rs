//! What is written through a raw pointer is a mutable place, and so is the
//! place that the pointer is read from: `deref_mut` and `index_mut` lead there
//! where the types have them, and `deref` and `index` elsewhere.

use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::rc::Rc;

/// Tells which of its functions leads to its value.
struct Traced<T>(&'static str, T);

impl<T> Deref for Traced<T> {
    type Target = T;

    fn deref(&self) -> &T {
        print!("{} ", self.0);
        &self.1
    }
}

impl<T> DerefMut for Traced<T> {
    fn deref_mut(&mut self) -> &mut T {
        print!("{}_mut ", self.0);
        &mut self.1
    }
}

struct Raw {
    at: *mut i32,
}

struct Slots([*mut i32; 2]);

impl Index<usize> for Slots {
    type Output = *mut i32;

    fn index(&self, at: usize) -> &*mut i32 {
        print!("index ");
        &self.0[at]
    }
}

impl IndexMut<usize> for Slots {
    fn index_mut(&mut self, at: usize) -> &mut *mut i32 {
        print!("index_mut ");
        &mut self.0[at]
    }
}

trait Change {
    fn change(&mut self);
    fn show(&self);
}

impl Change for i32 {
    fn change(&mut self) {
        *self += 1;
    }

    fn show(&self) {
        print!("{self} ");
    }
}

/// Without `DerefMut` it is the shared place that has the pointer.
unsafe fn set<T: Deref<Target = Raw>>(place: T, value: i32) {
    unsafe { *place.at = value };
}

#[repr(C)]
union Either {
    list: ManuallyDrop<Vec<u8>>,
    raw: ManuallyDrop<Raw>,
}

fn main() {
    let mut value = 1;
    let at = &raw mut value;
    let mut one = Traced("one", Raw { at });
    let mut two = Traced("two", Traced("in", Raw { at }));
    let mut slots = Slots([at; 2]);
    let mut list = Traced("list", Slots([at; 2]));
    unsafe {
        *one.at = 2;
        *one.at += 1;
        println!("assigned");
        (&mut *one.at).change();
        (*one.at).change();
        let _ = &raw mut *one.at;
        println!("borrowed");
        let _ = (*one.at, &*one.at);
        (*one.at).show();
        println!("read");
        *two.at = 3;
        *slots[1] = 4;
        *list[0] = 5;
        println!("{}", *slots[0]);
    }

    let shared = Rc::new(Raw { at });
    unsafe {
        *shared.at = 6;
        set(Traced("place", Raw { at }), 7);
        // The `*` says that a value may be dropped there.
        let mut either = Either {
            raw: ManuallyDrop::new(Raw { at }),
        };
        *(*either.raw).at += 1;
        either.list = ManuallyDrop::new(vec![1]);
        (*either.list).push(2);
        println!("{:?} {}", *either.list, *shared.at);
        ManuallyDrop::drop(&mut either.list);

        #[cfg(not_mut)]
        {
            let fixed = Traced("fixed", Raw { at });
            *fixed.at = 1;
        }
        #[cfg(indexed)]
        {
            let fixed = vec![at];
            let _ = &mut *fixed[0];
        }
        #[cfg(shared)]
        {
            let fixed = &one;
            *fixed.at = 1;
        }
        #[cfg(guarded)]
        {
            let cell = std::cell::RefCell::new(Raw { at });
            let guard = cell.borrow_mut();
            *guard.at = 1;
        }
        #[cfg(in_union)]
        {
            let mut either = Either {
                raw: ManuallyDrop::new(Raw { at }),
            };
            *either.raw.at = 1;
        }
        #[cfg(grown_in_union)]
        {
            let mut either = Either {
                list: ManuallyDrop::new(Vec::new()),
            };
            either.list.push(1);
        }
    }
}

#[cfg(generic)]
unsafe fn write<T: DerefMut<Target = Raw>>(place: T) {
    unsafe { *place.at = 1 };
}
