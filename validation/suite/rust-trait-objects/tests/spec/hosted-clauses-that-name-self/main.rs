// An object states the values of its supertraits' associated types. Of
// `<Self as Read<u16>>::Out` it states nothing where the supertrait is
// `Read<u8>`: the vtable's functions return what the value's type says, and an
// implementation for the object could say something else. So a trait whose
// signatures name such a type has no objects. A clause of the trait that names
// `Self` other than as its subject has no meaning for an object either.

trait Read<T: ?Sized> {
    type Out;
}

trait Mirror {
    type This: ?Sized;
}
impl<T: ?Sized> Mirror for T {
    type This = T;
}

#[cfg(other_arguments)]
fn wrong() {
    trait Reads: Read<u8, Out = u8>
    where
        <Self as Mirror>::This: Read<u16>,
    {
        fn read(&self) -> <Self as Read<u16>>::Out;
    }
    fn takes(_: &dyn Reads) {}
}

#[cfg(other_trait)]
fn wrong() {
    trait Shows {
        fn show(&self, other: &<Self as Mirror>::This);
    }
    fn takes(_: &dyn Shows) {}
}

#[cfg(clause)]
fn wrong() {
    trait Asked
    where
        u32: Read<Self>,
    {
        fn ask(&self);
    }
    fn takes(_: &dyn Asked) {}
}

#[cfg(clause_projection)]
fn wrong() {
    trait Asked: Read<u8>
    where
        u32: Read<Self::Out>,
    {
        fn ask(&self);
    }
    fn takes(_: &dyn Asked<Out = u8>) {}
}

#[cfg(parameter)]
fn wrong() {
    trait Asked<T>
    where
        T: Read<Self>,
    {
        fn ask(&self);
    }
    fn takes(_: &dyn Asked<u32>) {}
}

trait Both<T>: Read<Vec<T>> + Mirror<This = u8> {
    fn both(&self, text: <Self as Read<Vec<T>>>::Out) -> (Self::This, Self::Out);
}

trait Items: Read<u8>
where
    Self::Out: Iterator<Item = Self::Item>,
{
    type Item;
    fn first(&self) -> Option<<Self::Out as Iterator>::Item>;
}

struct Text(&'static str);

impl Read<u8> for Text {
    type Out = std::str::Chars<'static>;
}

impl Items for Text {
    type Item = char;
    fn first(&self) -> Option<char> {
        self.0.chars().next()
    }
}

fn first(items: &dyn Items<Out = std::str::Chars<'static>, Item = char>) -> Option<char> {
    items.first()
}

impl Read<Vec<char>> for u8 {
    type Out = String;
}

impl Both<char> for u8 {
    fn both(&self, text: String) -> (u8, String) {
        (*self, text)
    }
}

fn both(value: &dyn Both<char, This = u8, Out = String>) -> (u8, String) {
    value.both("both".into())
}

fn main() {
    println!("{:?}", first(&Text("text")));
    println!("{:?}", both(&2));
}
