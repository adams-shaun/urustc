//! A static may hold a foreign static's address. No borrow of a value made
//! from that address is promoted, since no evaluation can read the static.

unsafe extern "C" {
    static environ: *const *const u8;
}

static LOCAL: u8 = 7;

struct Table {
    rows: &'static [Row],
}

enum Row {
    Foreign(&'static *const *const u8),
    Own(&'static u8),
}
// The program never writes through `environ`.
unsafe impl Sync for Row {}

impl Table {
    const fn new(rows: &'static [Row]) -> Table {
        Table { rows }
    }
}

// The array is a part of the static's own value, as its borrow extends.
static EXTENDED: Table = Table {
    rows: &[Row::Foreign(unsafe { &environ }), Row::Own(&LOCAL)],
};
// A call's argument is not, and here it is promoted instead.
static PROMOTED: Table = Table::new(&[Row::Own(&LOCAL)]);

#[cfg(foreign)]
static CALLED: Table = Table::new(&[Row::Foreign(unsafe { &environ })]);

fn main() {
    for table in [&EXTENDED, &PROMOTED] {
        for row in table.rows {
            match row {
                Row::Foreign(address) => println!("{}", address.is_null()),
                Row::Own(value) => println!("{value}"),
            }
        }
    }
}
