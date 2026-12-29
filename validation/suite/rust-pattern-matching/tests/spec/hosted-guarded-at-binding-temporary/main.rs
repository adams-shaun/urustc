#[derive(Copy, Clone, PartialEq)]
enum Phase {
    A,
    B,
}

struct Wrapper {
    op: Op,
}

enum Op {
    First(u64),
    Second { x: u64 },
    Third { a: u64, b: u64 },
}

#[inline(never)]
fn get_ref(w: &Wrapper) -> &Op {
    &w.op
}

#[inline(never)]
fn eval_borrow(w: &Wrapper, phase: Phase) -> u64 {
    match &w.op {
        Op::First(v) if phase == Phase::A => *v,
        bound @ Op::Second { .. } if phase == Phase::B => match bound {
            Op::Second { x } => *x + 1,
            _ => 0,
        },
        Op::Third { a, b } if phase == Phase::B => *a + *b,
        _ => 99,
    }
}

#[inline(never)]
fn eval_call(w: &Wrapper, phase: Phase) -> u64 {
    match get_ref(w) {
        Op::First(v) if phase == Phase::A => *v,
        bound @ Op::Second { .. } if phase == Phase::B => match bound {
            Op::Second { x } => *x + 1,
            _ => 0,
        },
        Op::Third { a, b } if phase == Phase::B => *a + *b,
        _ => 99,
    }
}

fn main() {
    let w1 = Wrapper { op: Op::First(7) };
    let w2 = Wrapper { op: Op::Second { x: 20 } };
    let w3 = Wrapper { op: Op::Third { a: 10, b: 32 } };
    println!(
        "{} {} {} {} {} {}",
        eval_borrow(&w1, Phase::A),
        eval_borrow(&w2, Phase::B),
        eval_borrow(&w3, Phase::B),
        eval_call(&w1, Phase::A),
        eval_call(&w2, Phase::B),
        eval_call(&w3, Phase::B),
    );
}
