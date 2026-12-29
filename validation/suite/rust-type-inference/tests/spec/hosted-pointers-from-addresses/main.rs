//! An address says nothing of what is stored there. A cast of one to
//! `*const _` needs a pointee that something else says before the cast is
//! checked, and casts are checked after the rest of the body, in order.

fn show<T>(pointer: *const T) -> usize {
    std::mem::size_of::<T>() + pointer.addr()
}

fn give() -> u8 {
    3
}

fn main() {
    // A later argument, assignment or declaration says it.
    let first = 16usize as *const _;
    println!("{}", show::<u32>(first));

    let second = 8usize as *mut _;
    let typed: *mut u16 = second;
    println!("{}", typed.addr());

    let called = give as *const _;
    let unit: *const () = called;
    println!("{}", unit.is_null());

    // Only the pointee itself has to be known: a part of it may be open.
    let array = 4usize as *const [_; 3];
    let bytes: *const [u8; 3] = array;
    println!("{}", bytes.addr());

    // A reference has a pointee to give.
    let word = &"hello";
    let mut third = word as *const _;
    println!("{}", unsafe { *third });
    third = &"world" as *const _;
    println!("{}", unsafe { *third });

    // The cast that would say it is checked after this one.
    #[cfg(late)]
    {
        let mut fourth = 0usize as *const _;
        println!("{}", fourth == std::ptr::null());
        fourth = word as *const _;
        println!("{}", unsafe { *fourth });
    }
    #[cfg(function)]
    {
        let mut fourth = give as *const _;
        fourth = word as *const _;
        println!("{}", unsafe { *fourth });
    }
    #[cfg(part)]
    {
        let fourth = 4usize as *const [_; 3];
        println!("{}", fourth.is_null());
    }
}
