use core::sync::atomic::{AtomicUsize, Ordering};

static INPUT_DROPS: AtomicUsize = AtomicUsize::new(0);
static OUTPUT_DROPS: AtomicUsize = AtomicUsize::new(0);

struct Input {
    n: u64,
    _text: String,
}

impl Drop for Input {
    fn drop(&mut self) {
        INPUT_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Clone)]
struct Output {
    items: Vec<u64>,
}

impl Drop for Output {
    fn drop(&mut self) {
        OUTPUT_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

fn convert(input: Input) -> Output {
    let n = input.n;
    Output {
        items: vec![n, n + 1, n + 2],
    }
}

fn main() {
    {
        let converted = [
            Input {
                n: 1,
                _text: String::from("hello world 1234567890"),
            },
            Input {
                n: 2,
                _text: String::from("goodbye world 1234567890"),
            },
        ]
        .map(convert)
        .to_vec();
        assert_eq!(converted[0].items, vec![1, 2, 3]);
        assert_eq!(converted[1].items, vec![2, 3, 4]);
    }
    println!(
        "{} {}",
        INPUT_DROPS.load(Ordering::Relaxed),
        OUTPUT_DROPS.load(Ordering::Relaxed)
    );
}
