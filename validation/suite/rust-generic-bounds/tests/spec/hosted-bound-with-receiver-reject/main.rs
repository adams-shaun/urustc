// The receiver `Rc<Self>` declares the library's `LegacyReceiver`. The
// bounds of the signatures before it are still checked.

use std::rc::Rc;

trait Mark {}

struct Need<T: Mark>(T);

fn wrong(_: Need<String>) {}

struct Item;

impl Item {
    fn by(self: Rc<Self>) {}
}

fn main() {
    Rc::new(Item).by();
    let _ = wrong;
}
