// Two clauses that say the same but for lifetimes leave each of them two
// answers. One written for every lifetime (`for<'x>`) only leaves a use two, and a type's own bound
// comes before any clause about an auto trait.

trait Read<'a> {
    fn read(&self, text: &'a str) -> usize;
}

impl<'a> Read<'a> for u8 {
    fn read(&self, text: &'a str) -> usize {
        text.len() + *self as usize
    }
}

trait Pair<'a, 'b> {
    fn pair(&self, one: &'a str, two: &'b str) -> String;
}

impl<'a, 'b> Pair<'a, 'b> for u8 {
    fn pair(&self, one: &'a str, two: &'b str) -> String {
        format!("{one}{two}{self}")
    }
}

fn both<T>(reader: T) -> T
where
    for<'x, 'y> T: Pair<'x, 'y>,
    for<'x> T: Pair<'x, 'x>,
{
    #[cfg(either)]
    reader.pair("a", "b");
    reader
}

struct Reader<T>(T);

impl<'a, T: Read<'a>> Reader<&'a T> {
    fn same(&self, text: &'a str) -> usize
    where
        T: Read<'a>,
    {
        self.0.read(text)
    }
}

trait Lend<'a> {
    type Item: Send + Default;
}

impl<'a> Lend<'a> for u8 {
    type Item = &'a str;
}

fn bounded<'a, 'b, T: for<'x> Lend<'x>>() -> usize
where
    <T as Lend<'a>>::Item: Send + Sized,
    <T as Lend<'b>>::Item: Send + Sized,
{
    size_of::<<T as Lend<'a>>::Item>() / size_of::<usize>()
}

trait Both<'a>: Read<'a> + Pair<'a, 'a> {}
impl<'a> Both<'a> for u8 {}

fn implied<'a, T: Both<'a> + Read<'a>>(reader: T, text: &'a str) -> usize {
    reader.read(text)
}

#[cfg(two_lifetimes)]
fn wrong<'a, 'b, T: Read<'a> + Read<'b>>() {}

#[cfg(projected)]
fn wrong<'a, 'b, T: for<'x> Lend<'x>>()
where
    <T as Lend<'a>>::Item: Copy,
    <T as Lend<'b>>::Item: Copy,
{
}

#[cfg(with_every)]
fn wrong<'a, T: for<'x> Read<'x> + Read<'a>>() {}

#[cfg(of_the_impl)]
impl<'a, T: Read<'a>> Reader<&'a T> {
    fn other<'b>()
    where
        T: Read<'b>,
    {
    }
}

#[cfg(of_the_trait)]
trait Other<'a>: Read<'a> {
    fn other<'b>()
    where
        Self: Read<'b>,
    {
    }
}

#[cfg(supertraits)]
fn wrong<'a, 'b, T: Both<'a> + Read<'b>>() {}

fn main() {
    println!("{} {}", both(1).pair("a", "b"), Reader(&2).same("text"));
    println!("{} {}", bounded::<u8>(), implied(3, "text"));
}
