//! An optional wide pointer has no value where its address is null, so the tag
//! is read, compared and written as a pointer. That of a nonzero integer is an
//! integer.
use std::fmt::Display;
use std::hint::black_box;
use std::mem::size_of;
use std::num::NonZeroUsize;

#[derive(Clone, Copy)]
struct Found<'a> {
    by: &'a dyn Display,
    at: [u64; 3],
}

#[unsafe(no_mangle)]
#[inline(never)]
fn has_name(name: &Option<&str>) -> bool {
    matches!(name, Some(_))
}

#[unsafe(no_mangle)]
#[inline(never)]
fn has_list(list: &Option<Box<[u32]>>) -> bool {
    matches!(list, Some(_))
}

#[unsafe(no_mangle)]
#[inline(never)]
fn has_found(found: &Option<Found>) -> bool {
    matches!(found, Some(_))
}

#[unsafe(no_mangle)]
#[inline(never)]
fn has_count(count: &Option<(NonZeroUsize, usize)>) -> bool {
    matches!(count, Some(_))
}

#[unsafe(no_mangle)]
#[inline(never)]
fn forget<'a>(name: &mut Option<&'a str>) {
    *name = None;
}

/// The last of those with a smaller key than any before.
#[inline(never)]
fn least<'a>(all: &[Option<Found<'a>>]) -> Option<Found<'a>> {
    let mut best: Option<Found> = None;
    for found in all {
        if let Some(found) = *found {
            match best {
                None => best = Some(found),
                Some(before) if found.at[1] < before.at[1] => best = Some(found),
                Some(_) => {}
            }
        }
    }
    best
}

fn main() {
    assert_eq!(size_of::<Option<Found>>(), size_of::<Found>());
    assert_eq!(size_of::<Option<Box<[u32]>>>(), size_of::<Box<[u32]>>());
    // An empty name or list is not a missing one.
    let mut name = black_box(Some(""));
    print!("{}", has_name(&name));
    forget(&mut name);
    println!(" {} {name:?}", has_name(&name));
    let empty: Box<[u32]> = Box::new([]);
    println!(
        "{} {}",
        has_list(&black_box(Some(empty))),
        has_list(&black_box(None))
    );
    println!(
        "{} {}",
        has_count(&black_box(Some((NonZeroUsize::MIN, 0)))),
        has_count(&black_box(None))
    );
    let (text, number) = ("text", 7);
    let all = [
        None,
        Some(Found {
            by: &text,
            at: [1, 9, 1],
        }),
        Some(Found {
            by: &number,
            at: [2, 4, 2],
        }),
        None,
        Some(Found {
            by: &text,
            at: [3, 4, 3],
        }),
    ];
    let best = least(black_box(&all));
    print!("{} {}", has_found(&best), has_found(&least(&all[..1])));
    let best = best.unwrap();
    println!(" {} {:?}", best.by, best.at);
}
