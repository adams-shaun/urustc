//! A clause for every lifetime can be about an associated type. It holds for
//! each lifetime that a signature or a body names.

trait Lend<'a> {
    type Item;

    fn lend(&'a mut self) -> Self::Item;
}

trait Tag {
    type Name;

    fn name(&self) -> Self::Name;
}

impl Tag for &[u8] {
    type Name = usize;

    fn name(&self) -> usize {
        self.len()
    }
}

struct Chunks(Vec<u8>, usize);

impl<'a> Lend<'a> for Chunks {
    type Item = &'a [u8];

    fn lend(&'a mut self) -> &'a [u8] {
        self.1 += 1;
        &self.0[self.1 - 1..]
    }
}

struct Named<T: for<'a> Lend<'a, Item: Tag>>(<<T as Lend<'static>>::Item as Tag>::Name);

// The clause proves `<L as Lend<'z>>::Item: Tag`, which the result needs.
fn name<'z, L>(lender: &'z mut L) -> <<L as Lend<'z>>::Item as Tag>::Name
where
    L: for<'a> Lend<'a>,
    for<'a> <L as Lend<'a>>::Item: Tag,
{
    lender.lend().name()
}

fn both<'z, L>(lender: &'z mut L) -> [<L as Lend<'z>>::Item; 2]
where
    L: for<'a> Lend<'a, Item: Copy>,
{
    let item = lender.lend();
    [item, item]
}

#[cfg(not_copied)]
fn moved<'z, L: for<'a> Lend<'a>>(lender: &'z mut L) -> [<L as Lend<'z>>::Item; 2] {
    let item = lender.lend();
    [item, item]
}

trait Join<'a, 'b> {
    type Out;
}

impl<'a, 'b> Join<'a, 'b> for u8 {
    type Out = (&'a u8, &'b u8);
}

fn pair<'z, J>(out: <J as Join<'z, 'z>>::Out) -> [<J as Join<'z, 'z>>::Out; 2]
where
    J: for<'a, 'b> Join<'a, 'b>,
    for<'a> <J as Join<'a, 'a>>::Out: Copy,
{
    [out, out]
}

// The clause is about one lifetime in both places.
#[cfg(twice)]
fn unequal<'y, 'z, J>(out: <J as Join<'y, 'z>>::Out) -> [<J as Join<'y, 'z>>::Out; 2]
where
    J: for<'a, 'b> Join<'a, 'b>,
    for<'a> <J as Join<'a, 'a>>::Out: Copy,
{
    [out, out]
}

#[cfg(other_lifetime)]
fn one<'y, 'z, L>(name: <<L as Lend<'z>>::Item as Tag>::Name)
where
    L: for<'a> Lend<'a>,
    <L as Lend<'y>>::Item: Tag,
{
}

fn main() {
    let mut chunks = Chunks(vec![1, 2, 3, 4], 0);
    println!("{}", name(&mut chunks));
    println!("{:?}", both(&mut chunks));
    println!("{}", Named::<Chunks>(5).0);
    println!("{:?}", pair::<u8>((&1, &2)));
}
