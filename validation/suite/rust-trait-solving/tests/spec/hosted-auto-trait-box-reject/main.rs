// `Box<Shared>` counts as a local type for `From` or `Display`, but the
// library already says when a `Box` is `Send`.
use std::rc::Rc;

struct Shared(Rc<u32>);

unsafe impl Send for Box<Shared> {}

fn main() {
    println!("{}", Shared(Rc::new(1)).0);
}
