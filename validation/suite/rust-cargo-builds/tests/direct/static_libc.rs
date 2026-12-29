//! With `-C target-feature=+crt-static` a program has the C library in it.

use std::cell::Cell;

struct Closing(&'static str);

impl Drop for Closing {
    fn drop(&mut self) {
        println!("{} closes", self.0);
    }
}

thread_local! {
    static TILL: Cell<u32> = const { Cell::new(3) };
}

/// Whether the loader brought a shared C library.
fn is_shared() -> bool {
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
    maps.lines()
        .any(|line| line.contains("libc.so") || line.contains("libc-2"))
}

fn main() {
    assert_eq!(is_shared(), !cfg!(target_feature = "crt-static"));
    println!("static: {}", cfg!(target_feature = "crt-static"));

    // Unwinding, threads and their storage work without the shared libraries.
    let closed = std::panic::catch_unwind(|| {
        let _shop = Closing("shop");
        std::panic::resume_unwind(Box::new(7));
    });
    println!("{:?}", closed.unwrap_err().downcast_ref::<i32>());
    let till = std::thread::spawn(|| {
        TILL.set(TILL.get() + 1);
        TILL.get()
    });
    println!("{} {}", till.join().unwrap(), TILL.get());
    println!("{}", 2f64.powf(0.5));
}
