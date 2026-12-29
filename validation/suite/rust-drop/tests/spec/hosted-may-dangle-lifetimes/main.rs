//! A destructor may promise with `#[may_dangle]` that it does not use a
//! parameter: a lifetime or a type. The value it borrows for that lifetime may
//! then be gone when it runs. Such an impl is `unsafe`.
#![feature(dropck_eyepatch, negative_impls)]

struct Name(&'static str);

impl Drop for Name {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Its destructor uses `log` alone.
struct Entry<'name, 'log> {
    name: &'name Name,
    log: &'log Name,
}

unsafe impl<'log, #[may_dangle] 'name> Drop for Entry<'name, 'log> {
    fn drop(&mut self) {
        println!("entry in {}", self.log.0);
    }
}

#[cfg(safe)]
struct Safe<'name>(&'name Name);

#[cfg(safe)]
impl<#[may_dangle] 'name> Drop for Safe<'name> {
    fn drop(&mut self) {}
}

#[cfg(negative)]
struct Never(Name);

#[cfg(negative)]
impl !Drop for Never {}

fn main() {
    let log = Name("log");
    let entry;
    let name = Name("name");
    entry = Entry {
        name: &name,
        log: &log,
    };
    println!("{} {}", entry.name.0, entry.log.0);

    #[cfg(other)]
    let late;
    #[cfg(other)]
    let short = Name("short");
    #[cfg(other)]
    {
        late = Entry {
            name: &log,
            log: &short,
        };
    }
}
