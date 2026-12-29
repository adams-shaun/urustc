use getters::{Entry, Zone};

#[inline(never)]
fn sum_slice(xs: &[u64]) -> u64 {
    let mut s = 0u64;
    for &x in xs {
        s = s.wrapping_add(x);
    }
    s
}

#[inline(never)]
fn copy_large(src: &[u64; 646]) -> [u64; 646] {
    *src
}

fn sequential_large_borrows(seed: u64) -> u64 {
    let r1 = {
        let a = [seed; 64];
        sum_slice(&a)
    };
    let r2 = {
        let b = [seed + 1; 64];
        sum_slice(&b)
    };
    r1 + r2
}

fn overlapping_large_borrows(seed: u64) -> u64 {
    let a = [seed; 64];
    let b = [seed + 2; 64];
    sum_slice(&a) + sum_slice(&b)
}

#[unsafe(no_mangle)]
fn slot_of(zone: Zone) -> usize {
    zone.slot(3)
}

#[unsafe(no_mangle)]
fn current_of(entry: &Entry) -> u32 {
    entry.current()
}

fn main() {
    let mut slot_sum = 0usize;
    for raw in 0..=10u8 {
        slot_sum += Zone::new(raw, 1).slot(2);
    }
    slot_sum += slot_of(Zone::new(1, 0));
    let e1 = Entry { face_down: Some(7), copy: None, base: 1 };
    let e2 = Entry { face_down: None, copy: Some((9, false)), base: 2 };
    let e3 = Entry { face_down: None, copy: Some((9, true)), base: 3 };
    let large = [5u64; 646];
    let copied = copy_large(&large);
    println!(
        "{} {} {} {} {} {} {}",
        slot_sum,
        e1.current(),
        current_of(&e2),
        e3.current(),
        sequential_large_borrows(3),
        overlapping_large_borrows(4),
        copied[0] + copied[645]
    );
}
