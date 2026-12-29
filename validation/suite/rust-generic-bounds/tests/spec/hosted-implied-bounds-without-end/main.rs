//! A struct that stores itself for other type arguments can require more of
//! its parameters at each step.

trait Layer {
    type Below: Layer;

    fn size(&self) -> usize;
}

impl Layer for u8 {
    type Below = u16;

    fn size(&self) -> usize {
        1
    }
}

impl Layer for u16 {
    type Below = u8;

    fn size(&self) -> usize {
        2
    }
}

/// Requires `T: 'a`, and no more: what it stores has the same arguments.
struct Same<'a, T> {
    value: &'a T,
    next: Option<&'a Same<'a, T>>,
}

/// Requires `T: 'a` of the reference, and of `Vec<T>` again.
struct Wider<'a, T> {
    value: &'a T,
    next: Option<&'a Wider<'a, Vec<T>>>,
}

/// No lifetime, so nothing to require at each `T::Below`.
struct Stack<T: Layer> {
    top: T,
    below: Option<Box<Stack<T::Below>>>,
}

/// `T::Below: 'a`, `<T::Below as Layer>::Below: 'a` and so on.
#[cfg(endless)]
struct Endless<'a, T: Layer> {
    value: &'a T,
    next: Option<Box<Endless<'a, T::Below>>>,
}

#[cfg(mutual)]
struct Odd<'a, T: Layer> {
    next: Option<Box<Even<'a, T::Below>>>,
}

#[cfg(mutual)]
struct Even<'a, T: Layer> {
    value: &'a T,
    next: Option<Box<Odd<'a, T>>>,
}

/// Stating the first steps does not end them.
#[cfg(stated)]
struct Stated<'a, T: Layer>
where
    T: 'a,
    T::Below: 'a,
{
    value: &'a T,
    next: Option<Box<Stated<'a, T::Below>>>,
}

fn sum(same: &Same<'_, u32>) -> u32 {
    *same.value + same.next.map_or(0, sum)
}

fn total<T: Layer>(stack: &Stack<T>, steps: usize) -> usize {
    match &stack.below {
        Some(below) if steps > 0 => stack.top.size() + below.top.size(),
        _ => stack.top.size(),
    }
}

fn main() {
    let last = Same {
        value: &3,
        next: None,
    };
    let first = Same {
        value: &4,
        next: Some(&last),
    };
    println!("{}", sum(&first));
    let more = vec![1u8, 2];
    let next = Wider {
        value: &more,
        next: None,
    };
    let wider = Wider {
        value: &7u8,
        next: Some(&next),
    };
    println!(
        "{} {:?}",
        wider.value,
        wider.next.map(|w| (w.value.len(), w.next.is_none()))
    );
    let below = Stack {
        top: 5u16,
        below: None,
    };
    println!(
        "{}",
        total(
            &Stack {
                top: 5u8,
                below: Some(Box::new(below))
            },
            1
        )
    );
}
