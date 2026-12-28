//! Branches that each dereference to a slice whose element type is open.
//! Every branch is a coercion of its own, and borrows what it refers to.

/// A list that may be absent, as a box or as a vector.
struct Parts {
    names: Option<Box<[&'static str]>>,
    sizes: Option<Vec<u32>>,
}

impl Parts {
    fn names(&self) -> &[&'static str] {
        let out: &[_] = match self.names {
            Some(ref names) => names,
            None => &[],
        };
        out
    }

    fn sizes(&self) -> &[u32] {
        #[cfg(not(element))]
        let out: &[_] = if let Some(sizes) = &self.sizes {
            sizes
        } else {
            &[]
        };
        #[cfg(element)]
        let out: &[_] = if let Some(sizes) = &self.sizes {
            sizes
        } else {
            &["none"]
        };
        out
    }

    fn sizes_mut(&mut self) -> &mut [u32] {
        let out: &mut [_] = match self.sizes {
            Some(ref mut sizes) => sizes,
            None => &mut [],
        };
        out
    }
}

/// Counts the elements of a slice of any type.
fn count<T>(items: &[T]) -> usize {
    items.len()
}

/// Writes to one of two lists, then to the first again.
fn mark(first: bool, a: &mut Vec<u32>, b: &mut Box<[u32]>) -> u32 {
    let chosen: &mut [_] = match first {
        true => a,
        false => b,
    };
    chosen[0] += 10;
    let seen = chosen[0];
    a.push(seen);
    #[cfg(held)]
    let seen = seen + chosen[0];
    seen
}

/// Returns early unless the list is wanted: its only value is a branch's.
fn only(wanted: bool, a: &mut Vec<u32>) -> u32 {
    let chosen: &mut [u32] = match wanted {
        true => a,
        false => return 0,
    };
    chosen[0] += 1;
    let seen = chosen[0];
    a.push(seen);
    #[cfg(held_only)]
    let seen = seen + chosen[0];
    seen
}

/// Nothing is expected of the first branch, whose block moves `a`.
fn joined(first: bool, a: &mut [u32; 2], b: &mut [u32]) -> u32 {
    let chosen = if first { a } else { b };
    chosen[1] += 5;
    let seen = chosen[1];
    #[cfg(moved)]
    let seen = seen + a[0];
    seen
}

/// Reads an array through a slice, which a shared arm joins.
fn replaced(first: bool, a: &mut [u32; 2], b: &[u32]) -> u32 {
    let chosen = match first {
        true => b,
        false => a,
    };
    let seen = chosen[1];
    a[1] = 7;
    #[cfg(replaced)]
    let seen = seen + chosen[1];
    seen + a[1]
}

fn main() {
    let mut parts = Parts {
        names: Some(Box::new(["one", "two"])),
        sizes: Some(vec![3, 4, 5]),
    };
    parts.sizes_mut()[1] = 40;
    println!("{:?} {:?}", parts.names(), parts.sizes());

    let nested = Some(&parts.sizes);
    let total = count(match nested {
        Some(Some(sizes)) => sizes,
        _ => &[],
    });
    println!("{total}");

    let empty = Parts {
        names: None,
        sizes: None,
    };
    println!("{} {}", empty.names().len(), count(empty.sizes()));

    let (mut a, mut b) = (vec![1, 2], Box::from([5, 6]));
    println!(
        "{} {}",
        mark(true, &mut a, &mut b),
        mark(false, &mut a, &mut b)
    );
    println!("{} {}", only(true, &mut a), only(false, &mut a));
    println!("{a:?} {b:?}");

    let (mut a, mut b) = ([1, 2], [3, 4, 5]);
    println!(
        "{} {}",
        joined(true, &mut a, &mut b),
        joined(false, &mut a, &mut b)
    );
    println!(
        "{} {}",
        replaced(true, &mut a, &b),
        replaced(false, &mut a, &b)
    );
    println!("{a:?} {b:?}");
}
