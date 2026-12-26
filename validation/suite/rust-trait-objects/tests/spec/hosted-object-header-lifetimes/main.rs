// An implementation can name an object type over its own parameter. A use
// that selects it meets the bounds that the implementation states of the
// parameter's lifetimes.

use std::marker::PhantomData;

trait Answer<R> {
    fn answer(&self) -> R;
}

struct Fixed<R>(R);

impl<R: Copy> Answer<R> for Fixed<R> {
    fn answer(&self) -> R {
        self.0
    }
}

struct Kept<T: ?Sized>(PhantomData<T>);

trait Keep<T: ?Sized, R> {
    fn keep(self) -> Box<T>;
}

impl<'a, S: Answer<R> + 'a, R> Keep<dyn Answer<R> + 'a, R> for S {
    fn keep(self) -> Box<dyn Answer<R> + 'a> {
        Box::new(self)
    }
}

trait Name<R> {
    fn name(&self) -> &'static str;
}

impl<R: 'static> Name<R> for Kept<dyn Answer<R>> {
    fn name(&self) -> &'static str {
        "kept"
    }
}

fn keep<T: ?Sized, R, S: Keep<T, R>>(source: S) -> Box<T> {
    source.keep()
}

fn name<T: ?Sized, R>(kept: &Kept<T>) -> &'static str
where
    Kept<T>: Name<R>,
{
    kept.name()
}

static LIMIT: u32 = 7;

fn main() {
    let count = 5;
    let kept: Box<dyn Answer<&u32> + '_> = keep(Fixed(&count));
    println!("{}", kept.answer());
    println!("{}", name::<_, &u32>(&Kept::<dyn Answer<&'static u32>>(PhantomData)));
    let limit: Box<dyn Answer<&'static u32>> = keep(Fixed(&LIMIT));
    println!("{}", limit.answer());
}
