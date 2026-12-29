#![deny(warnings)]
//! A `mut` that nothing needs is a warning. It is needed for whatever changes
//! a variable that may have a value by then, be it a part, a mutable borrow or
//! a closure that does it.

use std::fmt::Debug;

#[derive(Clone, Copy, Debug)]
struct Pair {
    left: u8,
    right: u8,
}

impl Pair {
    fn turned(mut self) -> Pair {
        std::mem::swap(&mut self.left, &mut self.right);
        self
    }

    #[cfg(own_self)]
    #[allow(dead_code)]
    fn sum(mut self) -> u8 {
        self.left + self.right
    }
}

fn grow(mut list: Vec<u8>, #[allow(unused_mut)] mut by: u8) -> Vec<u8> {
    list.push(by);
    list
}

async fn later(mut sum: u8) -> u8 {
    sum += std::future::ready(1).await;
    sum
}

const LAST: u8 = {
    let mut at = 0;
    while at < 4 {
        at += 1;
    }
    at
};

macro_rules! counted {
    ($name:ident) => {
        let mut $name = 0;
        $name += 1;
    };
}

fn show(what: impl Debug) {
    println!("{what:?}");
}

fn main() {
    let mut pair = Pair { left: 1, right: 2 };
    pair.left += 2;
    show(pair.turned());
    show(grow(vec![1], LAST));

    // Each turn writes it, the first one too.
    let mut last;
    let mut turn = 0;
    loop {
        last = turn;
        turn += 1;
        if last == 2 {
            break;
        }
    }
    show(last);

    // The closure changes its own copy, but of a variable.
    let mut count = 5;
    let mut next = move || {
        count += 1;
        count
    };
    show((next(), next(), count));

    let mut boxed = Box::new((1, 2));
    boxed.1 = 3;
    show(boxed);

    let mut words = vec!["b", "a"];
    words.sort();
    let [mut first, second] = [words[0], words[1]];
    if first < second {
        first = second;
    }
    show(first);

    // It moves into the place that changes.
    let mut moved = vec![1];
    { moved }.push(2);

    counted!(calls);
    show(calls);

    // Nothing is ever written to it, or the name says enough.
    #[allow(unused_variables)]
    let mut never: u8;
    let mut _named = 1;
    drop(later(1));

    #[cfg(read)]
    {
        let mut idle = 1;
        show(idle);
    }
    #[cfg(late)]
    {
        let mut idle;
        if calls == 1 {
            idle = 1;
        } else {
            idle = 2;
        }
        show(idle);
    }
    #[cfg(part)]
    {
        let mut idle = Pair { left: 1, right: 2 };
        show(idle.left);
        show(idle.right);
    }
    #[cfg(taken)]
    {
        let mut idle = vec![1];
        show(idle.iter().max());
    }
    #[cfg(captured)]
    {
        let mut idle = || 1;
        show(idle());
    }
    #[cfg(copied)]
    {
        let mut idle = 1;
        let mut own = idle;
        own += 1;
        show(own);
    }
    #[cfg(parameter)]
    {
        let add = |mut a: u8| a + 1;
        show(add(1));
    }
    #[cfg(pattern)]
    if let Some(mut idle) = Some(1) {
        show(idle);
    }
    #[cfg(alternative)]
    match Ok::<u8, u8>(1) {
        Ok(mut idle) | Err(mut idle) => show(idle),
    }
    #[cfg(guarded)]
    match 3 {
        mut idle if idle > 2 => show(idle),
        _ => {}
    }
    #[cfg(in_async)]
    drop(async {
        let mut idle = 1;
        std::future::ready(idle).await
    });
    #[cfg(constant)]
    show(
        const {
            let mut idle = 1;
            idle
        },
    );
    #[cfg(reference)]
    {
        let mut target = 1;
        let mut idle = &mut target;
        *idle += 1;
        show(target);
    }
}
