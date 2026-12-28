//! Expectations of `dead_code` on items outside a compiler's own coverage of
//! that lint. One that does not look for unused fields, structs, traits or
//! methods cannot say that such an expectation failed, and stays silent. So
//! does rustc, which finds all of these.
#![deny(unfulfilled_lint_expectations)]

struct Packet {
    #[expect(dead_code, reason = "only sent")]
    checksum: u8,
}

#[expect(dead_code)]
struct Unused;

#[expect(dead_code)]
trait Extension {}

struct Codec;

impl Codec {
    #[expect(dead_code)]
    const VERSION: u8 = 1;

    #[expect(dead_code)]
    fn reset(&self) {}
}

enum Message {
    Data {
        #[expect(dead_code)]
        length: u8,
    },
}

#[expect(dead_code)]
mod later {
    pub struct Plan;
}

#[expect(dead_code)]
fn helper() {
    struct Local;
}

// A function itself is covered: this expectation fails once it is called.
#[expect(dead_code)]
fn covered() {}

fn main() {
    let _packet = Packet { checksum: 1 };
    let _codec = Codec;
    let _message = Message::Data { length: 2 };
    #[cfg(reachable)]
    covered();
    println!("nothing to report");
}
