// A cast between raw pointers keeps the vtable, so the target's object has the
// same trait, arguments and bound, whatever struct ends in it. Vtables of auto
// traits alone call nothing.
trait Shape<'a, T> {
    type Side;
    fn area(&self) -> T;
}

struct Square<'a>(&'a u32);

impl<'a> Shape<'a, u32> for Square<'a> {
    type Side = u8;
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

#[repr(transparent)]
struct Named<S: ?Sized>(S);

type Object<'a, 'b> = dyn Shape<'a, u32, Side = u8> + 'b;

fn named<'a, 'b>(shape: &Object<'a, 'b>) -> u32 {
    let wrapped = shape as *const Object<'a, 'b> as *const Named<Object<'a, 'b>>;
    unsafe { (*wrapped).0.area() }
}

fn unnamed<'a, 'b: 'c, 'c>(shape: *const Named<Object<'a, 'b>>) -> *const Object<'a, 'c> {
    &raw const (unsafe { &*shape }).0 as _
}

fn auto_traits(any: *const (dyn Send + '_)) -> *const (dyn Sync + Unpin + '_) {
    any as _
}

// A reference is no raw pointer yet: its cast is a coercion, which may leave
// out auto traits and the trait itself.
fn fewer_auto_traits<'a>(
    shape: &'a mut (dyn Shape<'a, u32, Side = u8> + Send + Sync + 'a),
) -> *mut Object<'a, 'a> {
    shape as *mut dyn Shape<'a, u32, Side = u8>
}

fn fewer_in_struct<'a>(
    shape: &'a Named<dyn Shape<'a, u32, Side = u8> + Send + 'a>,
) -> *const Named<Object<'a, 'a>> {
    shape as *const Named<dyn Shape<'a, u32, Side = u8>>
}

fn no_trait_left<'a>(shape: &'a (dyn Shape<'a, u32, Side = u8> + Send + 'a)) -> usize {
    size_of_val(unsafe { &*(shape as *const (dyn Send + 'a)) }) / size_of::<usize>()
}

#[cfg(reference_to_another_object)]
fn wrong(x: &dyn Send) -> *const dyn Sync {
    x as *const dyn Sync
}

#[cfg(another_trait)]
fn wrong(x: *const dyn ToString) -> *const Named<dyn std::fmt::Debug> {
    x as _
}

#[cfg(another_argument)]
fn wrong<'a>(
    x: *const dyn Shape<'a, u32, Side = u8>,
) -> *const Named<dyn Shape<'a, i32, Side = u8>> {
    x as _
}

#[cfg(another_value)]
fn wrong<'a>(
    x: *const dyn Shape<'a, u32, Side = u8>,
) -> *const Named<dyn Shape<'a, u32, Side = i8>> {
    x as _
}

#[cfg(no_vtable)]
fn wrong(x: *const u8) -> *const Named<dyn ToString> {
    x as _
}

#[cfg(more_auto_traits)]
fn wrong(x: *const dyn ToString) -> *const Named<dyn ToString + Send> {
    x as _
}

#[cfg(no_trait)]
fn wrong(x: *const (dyn ToString + Send)) -> *const Named<dyn Send> {
    x as _
}

#[cfg(longer_bound)]
fn wrong<'a>(x: *const Object<'a, 'a>) -> *const Object<'a, 'static> {
    x as *const Object<'a, 'static>
}

#[cfg(another_lifetime)]
fn wrong<'a, 'b>(x: *const Object<'a, 'static>) -> *const Named<Object<'b, 'static>> {
    x as *const Named<Object<'b, 'static>>
}

fn main() {
    let side = 7;
    let square = Named(Square(&side));
    println!("{}", named(&square.0));
    let again = unnamed(&square as *const Named<Square<'_>> as *const Named<Object<'_, '_>>);
    println!("{}", unsafe { (*again).area() });
    let any = auto_traits(&side as *const u32 as *const dyn Send);
    println!("{}", unsafe { size_of_val(&*any) });
    let mut square = Named(Square(&side));
    println!("{}", no_trait_left(&square.0));
    println!("{}", unsafe { (*fewer_in_struct(&square)).0.area() });
    println!("{}", unsafe { (*fewer_auto_traits(&mut square.0)).area() });
}
