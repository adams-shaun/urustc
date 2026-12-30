//! Sections by names of the program's own. A linker orders the parts of one by
//! what follows `$`, and leaves that out.

macro_rules! entry {
    ($name:ident, $value:expr) => {
        #[used]
        #[unsafe(link_section = ".mine$m")]
        static $name: u32 = $value;
    };
}

#[unsafe(link_section = ".mine$a")]
static START: u32 = 0;
#[unsafe(link_section = ".mine$z")]
static END: u32 = 0;
entry!(ONE, 7);
entry!(TWO, 11);
entry!(THREE, 13);

/// More than the eight bytes that a section's record has for a name.
#[unsafe(link_section = ".a_name_that_is_long")]
static LONG: [u8; 3] = *b"abc";

#[unsafe(link_section = ".mybss")]
static mut WRITTEN: [u32; 4] = [0; 4];

#[unsafe(link_section = ".mytext")]
#[inline(never)]
fn placed(by: u32) -> u32 {
    by * 3
}

fn main() {
    let (start, end) = (&raw const START, &raw const END);
    let all = (start as usize..end as usize).step_by(4).skip(1);
    let all: u32 = all
        .map(|at| unsafe { (at as *const u32).read_volatile() })
        .sum();
    println!("{all} {}", unsafe { (&raw const TWO).read_volatile() });
    println!("{:?}", std::str::from_utf8(&LONG));
    unsafe { WRITTEN[2] = placed(5) };
    println!("{:?}", unsafe { (&raw const WRITTEN).read() });
}
