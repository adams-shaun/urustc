//! A static with a `#[link_section]` is in the memory of the program and also
//! in that custom section of its module, where tools find it: the host, or
//! one that makes a component of the module.

/// The parts of one name are one section: those of the program in their order,
/// then those of the crates it needs.
#[unsafe(link_section = "notes")]
pub static FIRST: [u8; 4] = *b"one\n";

/// Nothing in the program uses this one.
#[unsafe(link_section = "notes")]
static SECOND: [u8; 4] = *b"two\n";

/// A section may have any name.
#[unsafe(link_section = "component-type:example:1.0/\"x\"")]
static NAMED: u32 = 0x3231_3030;

/// Its bytes are those at the start, whatever the program writes later.
#[unsafe(link_section = "before")]
static mut CHANGED: [u8; 3] = *b"abc";

#[repr(C)]
struct Record {
    tag: u8,
    // Padding is zero.
    value: u16,
    next: Option<&'static u8>,
}

#[unsafe(link_section = "record")]
static RECORD: Record = Record {
    tag: b'r',
    value: 0x7776,
    next: None,
};

/// Without bytes there is no section.
#[unsafe(link_section = "nothing")]
static EMPTY: [u8; 0] = [];

/// A function has no section of its own in a module.
#[unsafe(link_section = "code")]
fn function() -> usize {
    parts::parts()
}

/// This name stands for the functions that run before `main`.
#[unsafe(link_section = ".init_array")]
#[used]
static START: extern "C" fn() = {
    extern "C" fn start() {
        unsafe { CHANGED[0] = b'x' };
    }
    start
};

#[cfg(reference)]
#[unsafe(link_section = "wrong")]
static WRONG: &[u8] = b"a pointer to the bytes";

#[cfg(function_pointer)]
#[unsafe(link_section = "wrong")]
static WRONG: fn() = main;

#[cfg(nested)]
#[unsafe(link_section = "wrong")]
static WRONG: (u8, Option<&str>) = (1, Some(""));

fn main() {
    println!("{:?} {:#x} {}", FIRST, NAMED, function());
    println!("{:?}", unsafe { CHANGED });
    println!("{} {} {}", RECORD.tag, RECORD.value, RECORD.next.is_none());
    println!("{}", EMPTY.len());
}
