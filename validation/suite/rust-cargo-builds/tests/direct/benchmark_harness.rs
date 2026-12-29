#![feature(test, custom_test_frameworks, cfg_eval)]
//! Benchmarks beside tests: without `--bench`, libtest runs each once.

extern crate test;

#[bench]
fn sums(bencher: &mut test::Bencher) {
    bencher.iter(|| (1..5).sum::<u32>());
}

#[bench]
#[ignore = "not now"]
fn skipped(_: &mut test::Bencher) {}

#[test]
fn adds() {
    assert_eq!(1 + 1, 2);
}

mod inner {
    // The benchmark's parameter is no name that the function sees.
    #[bench]
    fn __bench(bencher: &mut test::Bencher) {
        bencher.iter(|| 3);
    }

    #[bench]
    #[should_panic]
    fn refused(_: &mut test::Bencher) {
        panic!("refused");
    }
}

#[cfg_eval]
#[derive(Default)]
struct Configured {
    #[cfg(not(test))]
    _missing: std::sync::Barrier,
    value: u8,
}

#[test]
fn configured() {
    assert_eq!(Configured::default().value, 0);
}
