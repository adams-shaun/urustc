// `*place = value` moves the value, whose size must be known when the program
// is compiled. A slice's or an object's isn't, although a place can refer to it:
// the old and the new value can differ in length or in type.

trait Shape {
    fn area(&self) -> u32;
    // `Self` may be unsized but where a clause or a supertrait sizes it.
    fn replace(&mut self, other: Self)
    where
        Self: Sized,
    {
        *self = other;
    }
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

struct Tagged<T: ?Sized>(u8, T);

fn put<T: ?Sized + Clone>(place: &mut T, value: &T) {
    *place = value.clone();
}

fn put_tagged<T: ?Sized>(place: &mut Tagged<T>, value: Tagged<T>)
where
    Tagged<T>: Sized,
{
    *place = value;
}

#[cfg(slices)]
fn wrong(place: &mut [u8], value: Box<[u8]>) {
    *place = *value;
}

#[cfg(objects)]
fn wrong(place: &mut Tagged<dyn Shape>, value: Box<dyn Shape>) {
    place.1 = *value;
}

#[cfg(parameters)]
fn wrong<T: ?Sized>(place: &mut T, value: Box<T>) {
    *place = *value;
}

#[cfg(projections)]
fn wrong<T: std::ops::Deref>(place: &mut T::Target, value: Box<T::Target>) {
    *place = *value;
}

#[cfg(in_a_pattern)]
fn wrong(place: &mut str, value: Box<str>) -> u8 {
    let count;
    (*place, count) = (*value, 1);
    count
}

fn main() {
    let mut square = Square(2);
    square.replace(Square(3));
    println!("{}", square.area());
    let mut words = [String::from("a"), String::from("b")];
    put(&mut words[0], &String::from("c"));
    let part: &mut [String] = &mut words;
    part[1] = String::from("d");
    println!("{part:?}");
    let mut tagged = Tagged(1, 2);
    put_tagged(&mut tagged, Tagged(3, 4));
    println!("{} {}", tagged.0, tagged.1);
}
