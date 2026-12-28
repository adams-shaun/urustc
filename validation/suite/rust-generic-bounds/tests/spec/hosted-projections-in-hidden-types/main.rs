//! The hidden type of `pairs` names lifetimes that its body infers, and so
//! do the projections that calling `keys` and `values` checks. That
//! `<K as Stored<'x>>::Slice` outlives the inferred `'x` is known by what
//! `&self` implies of it for `'a`, once `'x` is `'a`.

/// How keys and values of a map lie in its buffer.
trait Stored<'a> {
    type Slice: Lookup<Self, Item = Self::Item> + ?Sized;
    type Item: ?Sized + 'static;
}

trait Lookup<T: ?Sized> {
    type Item: ?Sized + 'static;
    fn item(&self, at: usize) -> Option<&Self::Item>;
    fn count(&self) -> usize;
}

impl<'a> Stored<'a> for u32 {
    type Slice = [u32];
    type Item = u32;
}

impl Lookup<u32> for [u32] {
    type Item = u32;
    fn item(&self, at: usize) -> Option<&u32> {
        self.get(at)
    }
    fn count(&self) -> usize {
        self.len()
    }
}

/// Words with spaces between them.
#[repr(transparent)]
struct Words(str);

impl<'a> Stored<'a> for str {
    type Slice = Words;
    type Item = str;
}

impl Words {
    fn new(text: &str) -> &Words {
        // SAFETY: `Words` is laid out as its `str`.
        unsafe { &*(text as *const str as *const Words) }
    }
}

impl Lookup<str> for Words {
    type Item = str;
    fn item(&self, at: usize) -> Option<&str> {
        self.0.split(' ').nth(at)
    }
    fn count(&self) -> usize {
        self.0.split(' ').count()
    }
}

struct Map<'a, K: Stored<'a> + ?Sized, V: Stored<'a> + ?Sized> {
    keys: &'a K::Slice,
    values: &'a V::Slice,
}

impl<'a, K: Stored<'a> + ?Sized, V: Stored<'a> + ?Sized> Map<'a, K, V> {
    #[cfg(not(any(longer, unbounded)))]
    fn pairs<'b>(&'b self) -> impl Iterator<Item = (&'a K::Item, &'a V::Item)> + 'b {
        self.keys().zip(self.values())
    }

    /// The iterators borrow the map, which need not live for `'a`.
    #[cfg(longer)]
    fn pairs<'b>(&'b self) -> impl Iterator<Item = (&'a K::Item, &'a V::Item)> + 'a {
        self.keys().zip(self.values())
    }

    /// Nothing says that the slices live for `'static`.
    #[cfg(unbounded)]
    fn pairs<'b>(&'b self) -> impl Iterator<Item = (&'a K::Item, &'a V::Item)> + 'static {
        self.keys().zip(self.values())
    }

    fn keys<'b>(&'b self) -> impl Iterator<Item = &'a K::Item> + 'b {
        (0..self.keys.count()).map(move |at| self.keys.item(at).unwrap())
    }

    fn values<'b>(&'b self) -> impl Iterator<Item = &'a V::Item> + 'b {
        (0..self.values.count()).map(move |at| self.values.item(at).unwrap())
    }
}

fn main() {
    let numbers = [3, 5, 8];
    let text = String::from("three five eight");
    let longest = {
        // The items outlive the map.
        let map: Map<'_, u32, str> = Map {
            keys: &numbers,
            values: Words::new(&text),
        };
        for (key, value) in map.pairs() {
            println!("{key} {value}");
        }
        map.pairs().max_by_key(|pair| pair.1.len()).unwrap()
    };
    println!("{longest:?}");
}
