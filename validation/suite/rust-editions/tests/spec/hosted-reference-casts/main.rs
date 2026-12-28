// A reference that a cast makes a raw pointer at once promises more than the
// pointer needs. `&raw const PLACE` does without.
#![deny(raw_borrows_via_references, unfulfilled_lint_expectations)]

struct Pair {
    left: u32,
    right: u32,
}

static LIMIT: u32 = 9;
const ZERO: u32 = 0;
type Pointer = *const u32;

fn seven() -> u32 {
    7
}

#[expect(raw_borrows_via_references)]
fn left_of(pair: &mut Pair) -> *mut u32 {
    &mut pair.left as *mut u32
}

fn main() {
    let mut pair = Pair { left: 1, right: 2 };
    let left = left_of(&mut pair);
    unsafe { *left += 10 };

    // A value has no place before the reference makes one.
    let of_constant = &ZERO as *const u32;
    let of_block = &{ pair.right } as *const u32;
    let of_call = &seven() as *const u32 as usize;
    // Neither a named type nor a conversion without a cast says "pointer".
    let named = &pair.right as Pointer;
    let converted: *const u32 = &pair.right;
    let raw = &raw const pair.right;

    #[cfg(field)]
    let _ = &pair.right as *const u32;
    #[cfg(parentheses)]
    let _ = (&mut (pair.right)) as *mut u32;
    #[cfg(a_static)]
    let _ = &LIMIT as *const _;
    #[cfg(dereference)]
    let _ = unsafe { &*raw as *const u32 as usize };
    #[cfg(closure)]
    let _ = |list: [u8; 2]| &list[1] as *const u8;

    println!("{} {}", pair.left, unsafe { *of_constant + *of_block });
    println!("{} {}", named == converted && converted == raw, of_call != 0);
    println!("{LIMIT}");
}
