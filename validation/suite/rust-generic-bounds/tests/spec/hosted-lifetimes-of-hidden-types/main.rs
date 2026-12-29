//! An `impl Trait` result has the auto traits of its hidden type under the
//! lifetimes that the caller gave: `unsafe impl Send for Pinned<'static>`
//! makes a result `Send` when the borrow it hides is `'static`.

struct Pinned<'a> {
    text: &'a str,
    seen: *const u8,
}
unsafe impl Send for Pinned<'static> {}

trait Shown {
    fn show(&self) -> usize;
}

impl Shown for Pinned<'_> {
    fn show(&self) -> usize {
        self.text.len() + usize::from(self.seen.is_null())
    }
}

/// The hidden type names `'text`, and the caller cannot see that it does not
/// name `'other`.
fn pinned<'text, 'other>(text: &'text str, other: &'other str) -> impl Shown + use<'text, 'other> {
    Pinned {
        text,
        seen: other.as_ptr(),
    }
}

fn counter<'text>(text: &'text str) -> impl Fn() -> usize + use<'text> {
    let pinned = Pinned {
        text,
        seen: text.as_ptr(),
    };
    move || {
        let pinned = &pinned;
        pinned.show()
    }
}

fn sent<T: Send>(value: T) -> T {
    value
}

trait Source {
    fn open(&self) -> impl Shown + Send;
}

struct Fixed(&'static str);
impl Source for Fixed {
    fn open(&self) -> impl Shown + Send {
        pinned(self.0, "")
    }
}

#[cfg(of_method)]
struct Owned(String);
#[cfg(of_method)]
impl Source for Owned {
    fn open(&self) -> impl Shown {
        pinned(&self.0, "")
    }
}

fn main() {
    let short = String::from("short");
    println!("{}", sent(pinned("for ever", &short)).show());
    println!("{}", pinned(&short, "for ever").show());
    #[cfg(short)]
    println!("{}", sent(pinned(&short, "for ever")).show());
    #[cfg(borrowed_too)]
    std::thread::scope(|scope| {
        let hidden = pinned(&short, "");
        scope.spawn(move || println!("{}", hidden.show()));
    });
    println!("{}", sent(counter("forever"))());
    #[cfg(by_closure)]
    println!("{}", sent(counter(&short))());
    println!("{}", Fixed("fixed").open().show());
    #[cfg(of_method)]
    println!("{}", Owned(short.clone()).open().show());
}
