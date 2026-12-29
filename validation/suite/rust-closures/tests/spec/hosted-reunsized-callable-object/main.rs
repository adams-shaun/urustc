fn call_mut(f: &mut dyn FnMut(u32, u32) -> u32, a: u32, b: u32) -> u32 {
    f(a, b)
}

fn wrap_mut<F: FnMut(u32, u32) -> u32>(mut f: F, a: u32, b: u32) -> u32 {
    call_mut(&mut f, a, b)
}

fn call_fn_large(f: &dyn Fn(u32) -> [u64; 4], x: u32) -> [u64; 4] {
    f(x)
}

fn wrap_fn<F: Fn(u32) -> [u64; 4]>(f: F, x: u32) -> [u64; 4] {
    call_fn_large(&f, x)
}

fn call_zero(f: &mut dyn FnMut() -> u32) -> u32 {
    f()
}

fn wrap_zero<F: FnMut() -> u32>(mut f: F) -> u32 {
    call_zero(&mut f)
}

fn main() {
    let mut acc = 10u32;
    let mut cb = |a: u32, b: u32| {
        acc += a * b;
        acc
    };
    let dyn_cb: &mut dyn FnMut(u32, u32) -> u32 = &mut cb;
    let r1 = wrap_mut(dyn_cb, 3, 4);

    let f = |x: u32| [x as u64, (x + 1) as u64, (x + 2) as u64, (x + 3) as u64];
    let dyn_f: &dyn Fn(u32) -> [u64; 4] = &f;
    let r2 = wrap_fn(dyn_f, 7);
    let r3 = wrap_fn(&dyn_f, 20);

    let mut count = 0u32;
    let mut z = || {
        count += 1;
        count
    };
    let dyn_z: &mut dyn FnMut() -> u32 = &mut z;
    let r4 = wrap_zero(dyn_z);

    println!("{r1} {acc} {r2:?} {r3:?} {r4} {count}");
}
