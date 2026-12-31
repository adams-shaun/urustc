// A client reads the value of another crate's whole constant, not that of a
// block inside its initializer.
use records::{AFTER_KIND, FLAGS, HAS_ROOM, LIMIT, PAGES, Pool, SCALED};

const ROOM: [u8; LIMIT as usize] = [0; LIMIT as usize];
const PAGES_AND_ONE: u32 = PAGES + 1;

fn main() {
    println!("offsets: {FLAGS} {AFTER_KIND} {HAS_ROOM}");
    println!("sums: {LIMIT} {SCALED} {}", Pool::SLOTS);
    println!("in a length: {}", ROOM.len());
    println!("a static: {PAGES} {PAGES_AND_ONE}");
    let bytes: Vec<u8> = (0..20).collect();
    println!("in a generic function: {:?}", records::flags_of(&bytes));
}
