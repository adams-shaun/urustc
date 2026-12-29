// `where Self::Mark: Named` in an implementation for every `Vec<T>` is a clause
// of `T`, although `Mark` is `()` for each and `()` is not `Named`. A use has to
// prove it. An object can do without the method.

trait Named {
    fn name(&self) -> &'static str;
}

trait Marked {
    type Mark: Default;
    fn number(&self) -> u8;
    fn label(&self) -> &'static str
    where
        Self::Mark: Named;
}

#[derive(Default)]
struct Sign;

impl Named for Sign {
    fn name(&self) -> &'static str {
        "sign"
    }
}

impl<T> Marked for Vec<T> {
    type Mark = ();
    fn number(&self) -> u8 {
        4
    }
    fn label(&self) -> &'static str
    where
        Self::Mark: Named,
    {
        Self::Mark::default().name()
    }
}

impl<T> Marked for (T, Sign) {
    type Mark = Sign;
    fn number(&self) -> u8 {
        5
    }
    fn label(&self) -> &'static str
    where
        Self::Mark: Named,
    {
        self.1.name()
    }
}

#[cfg(used)]
fn used() -> &'static str {
    vec![1u8].label()
}

#[cfg(of_one_type)]
trait Other {
    type Mark;
    fn name(&self)
    where
        Self::Mark: Named;
}

#[cfg(of_one_type)]
impl Other for u8 {
    type Mark = ();
    fn name(&self)
    where
        Self::Mark: Named,
    {
    }
}

#[cfg(written_out)]
struct Wrapper<T>(T);

#[cfg(written_out)]
impl<T> Wrapper<T> {
    fn name(&self)
    where
        (): Named,
    {
    }
}

fn main() {
    let object: &dyn Marked<Mark = ()> = &vec![1];
    println!("{} {}", object.number(), (7, Sign).label());
}
