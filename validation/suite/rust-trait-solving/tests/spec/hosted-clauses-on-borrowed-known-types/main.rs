// `for<'a> &'a Shelf: Source` names no type parameter, but lifetimes. Within
// `drain`, it decides `<&Shelf as Source>::Item` instead of the implementation,
// in the types of values and in the other clauses alike.

struct Shelf(Vec<u8>);

trait Source {
    type Item;
    fn items(self) -> Vec<Self::Item>;
}

impl<'a> Source for &'a Shelf {
    type Item = &'a u8;
    fn items(self) -> Vec<&'a u8> {
        self.0.iter().collect()
    }
}

trait Sink<X> {
    fn put(&mut self, item: X);
}

impl<X> Sink<X> for Vec<X> {
    fn put(&mut self, item: X) {
        self.push(item);
    }
}

fn drain<'s, F>(shelf: &'s Shelf, mut each: F)
where
    for<'a> &'a Shelf: Source,
    F: FnMut(<&'s Shelf as Source>::Item),
{
    for item in shelf.items() {
        each(item);
    }
}

fn fill<'s, S>(shelf: &'s Shelf, sink: &mut S)
where
    &'s Shelf: Source,
    S: Sink<<&'s Shelf as Source>::Item>,
{
    for item in shelf.items() {
        sink.put(item);
    }
}

#[cfg(decided)]
fn decided<'s, F>(byte: &'s u8, mut each: F)
where
    for<'a> &'a Shelf: Source,
    F: FnMut(<&'s Shelf as Source>::Item),
{
    each(byte);
}

#[cfg(given)]
fn given<'s, S>(byte: &'s u8, sink: &mut S)
where
    &'s Shelf: Source,
    S: Sink<<&'s Shelf as Source>::Item>,
{
    sink.put(byte);
}

fn main() {
    let shelf = Shelf(vec![1, 2, 3]);
    let mut sum = 0;
    drain(&shelf, |byte| sum += *byte);
    println!("{sum}");
    let mut kept = Vec::new();
    fill(&shelf, &mut kept);
    println!("{kept:?}");
    #[cfg(decided)]
    decided(&1, |_| {});
    #[cfg(given)]
    given(&1, &mut kept);
}
