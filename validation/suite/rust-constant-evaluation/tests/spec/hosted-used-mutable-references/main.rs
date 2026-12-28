//! Array lengths computed through mutable references that are used more
//! than once.

const fn add(x: &mut usize, n: usize) -> &mut usize {
    *x += n;
    x
}

struct Counter {
    n: usize,
}

impl Counter {
    const fn up(&mut self) -> &mut Counter {
        self.n += 1;
        self
    }

    const fn get(&self) -> usize {
        self.n
    }
}

type Stored = [u8; {
    let mut x = 2;
    let y = &mut x;
    *y = 4;
    *y
}];

type Added = [u8; {
    let mut x = 1;
    let y = &mut x;
    add(y, 2);
    *add(y, 3) += 1;
    *y
}];

type Reborrowed = [u8; {
    let mut x = 2;
    let y = &mut x;
    let z = &mut *y;
    *z = 5;
    let shared = &*y;
    *shared + *y
}];

type Counted = [u8; {
    let mut c = Counter { n: 1 };
    let r = &mut c;
    r.up();
    r.up().up();
    r.n += 1;
    r.get() + r.n
}];

type Doubled = [u8; {
    let mut x = [1, 2, 3];
    let y = &mut x;
    let mut i = 0;
    while i < y.len() {
        y[i] *= 2;
        i += 1;
    }
    y[0] + y[2]
}];

#[cfg(moved)]
type Moved = [u8; {
    let mut x = 1;
    let y = &mut x;
    let z = y;
    *z += 1;
    *y
}];
#[cfg(moved)]
const LEN: usize = size_of::<Moved>();

fn main() {
    println!("{}", size_of::<Stored>());
    println!("{}", size_of::<Added>());
    println!("{}", size_of::<Reborrowed>());
    println!("{}", size_of::<Counted>());
    println!("{}", size_of::<Doubled>());
}
