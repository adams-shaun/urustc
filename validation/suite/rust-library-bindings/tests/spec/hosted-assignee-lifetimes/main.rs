//! A record assignee gives its places references that live as long as those
//! of the value it takes apart.

struct Entry<'a> {
    name: &'a String,
    count: u32,
}

struct Pair<'a, 'b, T> {
    left: &'a T,
    right: &'b mut T,
}

/// The parts keep their own lifetimes.
fn split<'a, 'b>(pair: Pair<'a, 'b, String>) -> (&'a String, &'b mut String) {
    let (left, right);
    Pair { right, left } = pair;
    (left, right)
}

/// A written lifetime is the value's or a shorter one.
fn shortened<'a, 'b: 'a>(entry: Entry<'b>) -> &'a String {
    let name;
    Entry::<'a> { name, .. } = entry;
    name
}

#[cfg(SHORT)]
fn extended<'a>(entry: Entry<'a>) -> &'static String {
    let name;
    Entry { count: _, name } = entry;
    name
}

#[cfg(WRITTEN)]
fn written<'a>(entry: Entry<'a>) -> &'a String {
    let name;
    Entry::<'static> { name, count: _ } = entry;
    name
}

fn main() {
    let outer = String::from("outer");
    let mut name = &outer;
    let mut total = 1;
    println!("{name} {total}");
    {
        let inner = String::from("inner");
        let shown;
        Entry {
            name: shown,
            count: total,
        } = Entry {
            name: &inner,
            count: 2,
        };
        println!("{shown} {total}");
        #[cfg(DANGLING)]
        {
            Entry { name, count: _ } = Entry {
                name: &inner,
                count: 2,
            };
        }
        #[cfg(NESTED)]
        {
            [(Entry { name, .. }, total)] = [(
                Entry {
                    name: &inner,
                    count: 2,
                },
                3,
            )];
        }
    }
    println!("{name} {total}");
    Entry { name, count: total } = Entry {
        name: &outer,
        count: total + 1,
    };
    println!("{name} {total}");

    let mut text = String::from("text");
    let (left, right) = split(Pair {
        left: &outer,
        right: &mut text,
    });
    #[cfg(MUTABLE)]
    text.push('?');
    right.push('!');
    println!(
        "{left} {right} {}",
        shortened(Entry {
            name: &outer,
            count: 0
        })
    );
    #[cfg(SHORT)]
    extended(Entry {
        name: &outer,
        count: 0,
    });
    #[cfg(WRITTEN)]
    written(Entry {
        name: &outer,
        count: 0,
    });
}
