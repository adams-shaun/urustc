//! Inputs whose cost must not grow faster than they do.

use super::tests::optimized_host_object;
use std::fmt::Write;

/// Four switches of `arms` cases each. Behind each of them, two values are
/// joined from the two of the switch before, which are tests at first.
fn joined_answers(arms: usize) -> String {
    let mut text = String::from(
        "function @answer(%x : i64, %p : ptr) -> i64 {
  block ^entry:
    %a0 = cmp ugt i64 %x, 7
    %b0 = cmp ult i64 %x, 3
    jump ^level1
",
    );
    for level in 1..=4 {
        let last = level - 1;
        let _ = write!(
            text,
            "  block ^level{level}:
    %s{level} = load volatile i64 %p
    switch %s{level}, ^other{level}"
        );
        for arm in 0..arms {
            let _ = write!(text, ", {arm}:^arm{level}_{arm}");
        }
        let (mut one, mut two) = (String::new(), String::new());
        for arm in 0..arms {
            let _ = write!(
                text,
                "\n  block ^arm{level}_{arm}:
    store volatile i64 {arm}, %p
    jump ^join{level}"
            );
            let (a, b) = if arm % 2 == 0 { ("a", "b") } else { ("b", "a") };
            let _ = write!(one, "^arm{level}_{arm}: %{a}{last}, ");
            let _ = write!(two, "^arm{level}_{arm}: %{b}{last}, ");
        }
        let next = match level {
            4 => String::from("done"),
            _ => format!("level{}", level + 1),
        };
        let _ = write!(
            text,
            "
  block ^other{level}:
    jump ^join{level}
  block ^join{level}:
    %a{level} = phi i64 [{one}^other{level}: 0]
    %b{level} = phi i64 [{two}^other{level}: 1]
    jump ^{next}
"
        );
    }
    text + "  block ^done:
    %set = cmp ne i64 %a4, 0
    %one = convert zext i64 u8 %set
    %sum = binary add i64 %one, %b4
    return i64 %sum
}
"
}

/// Whether a joined value is zero or one was asked once for each way to it:
/// 200 to the power of 4 times here.
#[test]
fn a_value_joined_from_wide_joins_is_not_followed_on_every_path() {
    let out = optimized_host_object(&joined_answers(200));
    assert!(!out.sections.is_empty());
}
