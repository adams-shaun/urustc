//! A section may have any name without a null character.

use std::hint::black_box;

// Tools read records like this one from the names of an object's sections.
#[unsafe(link_section = r#"{"package":"sections","tag":"note","data":"a = {}, b"}"#)]
#[used]
static RECORD: u8 = 3;

#[unsafe(link_section = "data-of/ours: $1, 'é'\t\n")]
static NUMBERS: [u16; 3] = [1, 20, 300];

#[unsafe(link_section = "back\\slash \"quoted\"")]
static mut COUNTER: u32 = 40;

// A custom section of a WebAssembly module holds no address, and needs a name.
#[cfg_attr(not(target_family = "wasm"), unsafe(link_section = "9.pointers"))]
static TEXT: &str = "text";

// It is a section of its own, whatever the assembler makes of such a name.
#[unsafe(link_section = ".mine,\"aw\",@nobits#")]
static ASSEMBLER: u64 = 0x1234;

#[unsafe(link_section = "code of ours")]
#[inline(never)]
fn next(x: u32) -> u32 {
    x + 1
}

// An empty name selects no section of an object.
#[cfg_attr(not(target_family = "wasm"), unsafe(link_section = ""))]
static PLAIN: u8 = 7;

struct Meter(u32);

impl Meter {
    #[unsafe(link_section = "code-of-methods")]
    #[inline(never)]
    fn read(&self) -> u32 {
        self.0 * 2
    }
}

#[cfg(NULL)]
#[unsafe(link_section = "a\0b")]
static NULL: u8 = 0;

fn main() {
    println!("{} {:?}", black_box(&RECORD), black_box(&NUMBERS));
    let counter = unsafe {
        COUNTER += 1;
        *black_box(&raw const COUNTER)
    };
    println!("{counter} {} {:x}", black_box(&TEXT), black_box(&ASSEMBLER));
    println!("{} {}", black_box(next)(1), black_box(&PLAIN));
    println!("{}", black_box(Meter(4)).read());
}
