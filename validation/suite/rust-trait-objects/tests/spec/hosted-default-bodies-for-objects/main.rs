//! A provided method with `Self: ?Sized` also runs for the trait object
//! itself: `Self` is then `dyn Named`. It has no vtable entry of its own
//! when its bound or an argument asks for more than an object gives.

use std::any::type_name;

mod inner {
    /// Outside of its module, nobody can name the argument to override.
    pub struct Internal;
}

trait Named {
    fn order(&self) -> u32 {
        1
    }

    fn type_name(&self, _: inner::Internal) -> &'static str
    where
        Self: 'static,
    {
        type_name::<Self>()
    }
}

struct Seven;

impl Named for Seven {
    fn order(&self) -> u32 {
        7
    }
}

fn name_of<T: ?Sized + Named + 'static>(value: &T) -> &'static str {
    let name = T::type_name(value, inner::Internal);
    name.rsplit("::").next().unwrap_or(name)
}

fn order_of<T: ?Sized + Named>(value: &T) -> u32 {
    T::order(value)
}

struct Owner<T: ?Sized>(Box<T>);

impl<T: Named + ?Sized + 'static> Owner<T> {
    fn name(self) -> &'static str {
        name_of::<T>(&self.0)
    }
}

impl dyn Named {
    fn title(&self) -> &'static str {
        name_of::<Self>(self)
    }
}

fn main() {
    let object: &dyn Named = &Seven;
    println!("{} {}", order_of(object), order_of(&Seven));
    // The object forwards the call to the method of `Seven`.
    println!("{} {}", name_of(object), name_of(&Seven));
    println!("{}", object.title());
    println!("{}", Owner::<dyn Named>(Box::new(Seven)).name());
}
