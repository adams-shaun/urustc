//! `let _ = value` keeps nothing: a lock is released at once, and a
//! `DropGuard`'s function runs at once. Both are errors by default.

use std::mem::DropGuard;
use std::sync::{Mutex, RwLock};

struct Entry<T> {
    #[allow(dead_code)]
    guard: T,
    id: u8,
}

fn main() {
    let count = Mutex::new(1);
    let table = RwLock::new(2);

    // Released before the next line, which would otherwise wait forever.
    #[expect(let_underscore_lock)]
    let _ = count.lock();
    #[expect(let_underscore_lock)]
    let _ = count.lock().unwrap();
    // So is a part that a longer pattern leaves out.
    #[expect(let_underscore_lock)]
    let Entry { guard: _, id } = Entry {
        guard: table.read(),
        id: 7,
    };

    // A name keeps the lock, and a call says that it is not wanted.
    let _held = count.lock();
    println!("{id} {}", count.try_lock().is_err());
    drop(_held);
    drop(table.read());
    // Only a lock's own type counts, or a result of taking it.
    let _ = Some(table.write());

    #[expect(let_underscore_drop_guard)]
    let _ = DropGuard::new("first", |name| println!("{name}"));
    let _last = DropGuard::new("last", |name| println!("{name}"));
    println!("second");

    #[cfg(lock)]
    let _ = count.lock();
    #[cfg(assigned)]
    {
        _ = table.read();
    }
    #[cfg(guard)]
    let _ = DropGuard::new(1, |_| ());
}
