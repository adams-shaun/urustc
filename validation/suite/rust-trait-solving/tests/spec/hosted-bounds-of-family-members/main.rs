// What a trait declares of its generic associated type holds for every use of
// it, before any impl for all types is asked.
trait Store {
    #[cfg(not(not_copy))]
    type Rows<'a>: Iterator<Item: Copy + Into<u64>>
    where
        Self: 'a;
    #[cfg(not_copy)]
    type Rows<'a>: Iterator<Item: Into<u64>>
    where
        Self: 'a;
    #[cfg(not(not_declared))]
    type Key<'a>: Into<u8> + Copy
    where
        Self: 'a;
    #[cfg(not_declared)]
    type Key<'a>: Copy
    where
        Self: 'a;
    fn rows(&self) -> Self::Rows<'_>;
    fn key(&self) -> Self::Key<'_>;
}

fn key<S: Store>(store: &S) -> u8 {
    let key = store.key();
    let _again = key;
    key.into()
}

fn sum<S: Store>(store: &S) -> u64 {
    store.rows().map(Into::into).sum()
}

fn twice<S: Store>(store: &S) -> u64 {
    let mut total = 0;
    for row in store.rows() {
        let same = row;
        total += Into::<u64>::into(row) + same.into();
    }
    total
}

// With two bounds on `Into` the target has to be known.
trait Both {
    type Part<'a>: Into<u16> + Into<u32>
    where
        Self: 'a;
    fn part(&self) -> Self::Part<'_>;
}

fn both<B: Both>(value: &B) -> (u16, u32) {
    #[cfg(not(two_targets))]
    {
        (value.part().into(), value.part().into())
    }
    #[cfg(two_targets)]
    {
        let first = value.part().into();
        (0, first.count_ones())
    }
}

struct Table(Vec<u32>);

#[derive(Clone, Copy)]
struct First(u8);

impl From<First> for u8 {
    fn from(first: First) -> u8 {
        first.0
    }
}

impl Store for Table {
    type Rows<'a> = std::iter::Copied<std::slice::Iter<'a, u32>>;
    type Key<'a> = First;
    fn rows(&self) -> Self::Rows<'_> {
        self.0.iter().copied()
    }
    fn key(&self) -> First {
        First(self.0[0] as u8)
    }
}

impl Both for Table {
    type Part<'a> = u8;
    fn part(&self) -> u8 {
        self.0[1] as u8
    }
}

fn main() {
    let table = Table(vec![7, 8, 9]);
    println!("{} {} {}", key(&table), sum(&table), twice(&table));
    println!("{:?}", both(&table));
}
