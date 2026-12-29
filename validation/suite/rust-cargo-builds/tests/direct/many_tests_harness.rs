//! A harness with many tests uses constant descriptors instead of per-test runtime calls.
macro_rules! ten {
    ($m:ident) => {
        mod $m {
            #[test]
            fn t0() { assert_eq!(0 + 1, 1); }
            #[test]
            fn t1() { assert_eq!(1 + 1, 2); }
            #[test]
            fn t2() { assert_eq!(2 + 1, 3); }
            #[test]
            fn t3() { assert_eq!(3 + 1, 4); }
            #[test]
            fn t4() { assert_eq!(4 + 1, 5); }
            #[test]
            fn t5() { assert_eq!(5 + 1, 6); }
            #[test]
            fn t6() { assert_eq!(6 + 1, 7); }
            #[test]
            fn t7() { assert_eq!(7 + 1, 8); }
            #[test]
            fn t8() { assert_eq!(8 + 1, 9); }
            #[test]
            fn t9() { assert_eq!(9 + 1, 10); }
        }
    };
}

macro_rules! hundred {
    ($m:ident) => {
        mod $m {
            ten!(a);
            ten!(b);
            ten!(c);
            ten!(d);
            ten!(e);
            ten!(f);
            ten!(g);
            ten!(h);
            ten!(i);
            ten!(j);
        }
    };
}

hundred!(h0);
hundred!(h1);
hundred!(h2);
hundred!(h3);
hundred!(h4);
