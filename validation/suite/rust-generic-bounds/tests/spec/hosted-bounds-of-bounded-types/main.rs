// The clause of `Accumulator` is on the item of its supertrait. In `Store` the
// equality `Item = Self::Memory` says which type that is, and `Memory` has the
// bound that the clause needs.
trait Radix {
    type Item;
    fn item(&self) -> Self::Item;
}

trait Register: Copy {
    fn name(self) -> &'static str;
}

trait Accumulator: Radix
where
    <Self as Radix>::Item: Register,
{
    fn describe(&self) -> &'static str {
        self.item().name()
    }
}

trait Store {
    #[cfg(not(unbounded))]
    type Memory: Register;
    #[cfg(unbounded)]
    type Memory;
    type Access: Accumulator<Item = Self::Memory>;
    fn access(&self) -> Self::Access;
}

#[derive(Clone, Copy)]
struct Eax;
struct Wide;
struct Bits;

impl Register for Eax {
    fn name(self) -> &'static str {
        "eax"
    }
}

impl Radix for Wide {
    type Item = Eax;
    fn item(&self) -> Eax {
        Eax
    }
}

impl Accumulator for Wide {}

impl Store for Bits {
    type Memory = Eax;
    type Access = Wide;
    fn access(&self) -> Wide {
        Wide
    }
}

fn main() {
    println!("{}", Bits.access().describe());
}
