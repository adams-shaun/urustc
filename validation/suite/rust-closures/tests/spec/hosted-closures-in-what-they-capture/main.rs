//! A closure can be stored in the struct whose other fields it captures,
//! but its type cannot name itself.

use std::cell::{Cell, RefCell};

struct Button<F> {
    clicks: Cell<u32>,
    action: RefCell<Option<F>>,
}

impl<F: Fn(u32)> Button<F> {
    fn click(&self, by: u32) {
        if let Some(action) = &*self.action.borrow() {
            action(by);
        }
    }
}

fn main() {
    let button = Button {
        clicks: Cell::new(0),
        action: RefCell::new(None),
    };
    // Only the field is captured, whose type does not name the closure.
    #[cfg(not(whole_variable))]
    let count = |by| button.clicks.set(button.clicks.get() + by);
    #[cfg(whole_variable)]
    let count = |by| {
        let whole = &button;
        whole.clicks.set(whole.clicks.get() + by);
    };
    *button.action.borrow_mut() = Some(count);
    button.click(2);
    button.click(3);
    println!("{}", button.clicks.get());

    let mut steps = Vec::new();
    let offset = 10;
    let first = move |x: i32| x + offset;
    steps.push(first);
    steps.push(first);
    // The type of `length` names `first`, not the other way around.
    let length = || steps.len() as i32;
    let both = || first(length()) + length();
    println!("{} {}", steps[1](5), both());

    #[cfg(through_another)]
    {
        let mut kept = Vec::new();
        let size = || kept.len();
        let twice = move || size() * 2;
        kept.push(twice);
    }
    #[cfg(async_block)]
    {
        let mut waiting = Vec::new();
        waiting.push(async { waiting.len() });
    }
    #[cfg(nested_closure)]
    {
        let mut inner = None;
        let outer = || {
            let look = || inner.is_some();
            look()
        };
        inner = Some(outer);
    }
}
