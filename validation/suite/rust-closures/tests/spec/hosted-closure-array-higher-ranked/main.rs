struct Holder {
    value: u32,
}

fn pick(flag: bool) -> fn(&mut Holder) {
    if flag {
        |h: &mut Holder| h.value += 5
    } else {
        |h: &mut Holder| h.value *= 2
    }
}

fn main() {
    let mut sum = 0u32;
    for mutate in [
        |h: &mut Holder| h.value += 1,
        |h: &mut Holder| h.value += 10,
        |h: &mut Holder| h.value *= 3,
    ] {
        let mut local = Holder { value: 4 };
        mutate(&mut local);
        sum += local.value;
    }

    let step = pick(true);
    let mut a = Holder { value: 2 };
    step(&mut a);
    let mut b = Holder { value: 7 };
    step(&mut b);

    let f = if sum > 0 {
        |h: &mut Holder| h.value += 100
    } else {
        |h: &mut Holder| h.value += 200
    };
    let mut c = Holder { value: 3 };
    f(&mut c);
    let mut d = Holder { value: 4 };
    f(&mut d);

    println!("{} {} {} {} {}", sum, a.value, b.value, c.value, d.value);
}
