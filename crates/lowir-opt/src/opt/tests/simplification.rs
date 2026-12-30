use super::{optimize, parse_program};
use crate::optimizer_h::OptimizerStats;
use crate::passes_h::with_function_context;
use crate::value_simplify_cpp::SIMPLIFY_VALUES;

fn finishes(source: &str) {
    let mut program = parse_program(source);
    let mut stats = OptimizerStats::default();
    with_function_context(&mut program, 0, &mut stats, 3, |c| {
        assert!(
            (SIMPLIFY_VALUES.run)(c).unwrap(),
            "nothing done in {source}"
        );
        c.version += 1;
        assert!(
            !(SIMPLIFY_VALUES.run)(c).unwrap(),
            "work left over in {source}"
        );
    });
}

#[test]
fn a_run_of_simplification_leaves_nothing_to_a_second_one() {
    // The remainder is a mask, which joins the mask before it.
    finishes(
        "
function @rest(%x : i32) -> i32 {
  block ^entry:
    %m = binary and i32 %x, 1023
    %r = binary mod i32 %m, 8
    return i32 %r
}",
    );
    // The part that is read is below two others.
    finishes(
        "
function @part(%a : u8, %b : u8, %c : u8) -> u8 {
  block ^entry:
    %a8 = convert zext i64 u8 %a
    %b8 = convert zext i64 u8 %b
    %c8 = convert zext i64 u8 %c
    %b1 = binary shl i64 %b8, 8
    %c2 = binary shl i64 %c8, 16
    %two = binary or i64 %a8, %b1
    %all = binary or i64 %two, %c2
    %r = convert trunc u8 i64 %all
    return u8 %r
}",
    );
    // The product has the order of operands that every product gets.
    finishes(
        "
function @both(%x : i32, %y : i32, %out : ptr) -> i32 {
  block ^entry:
    %r = binary mod i32 %x, %y
    %q = binary div i32 %x, %y
    store i32 %q, %out
    return i32 %r
}",
    );
    // The test names its value directly from the start.
    finishes(
        "
function @choice(%x : i32) -> i64 {
  block ^entry:
    %unused = binary add i32 %x, 0
    %some = cmp uge i32 %x, 5
    return i64 %some
}",
    );
}

/// Both numbers lie just above the middle of two `f32`, and lose that with a
/// step through an `f64`, which is all that an Arm Mac has for `long double`.
#[test]
fn a_known_integer_is_rounded_once() {
    for (op, integer, rounded) in [
        ("uitofp", "9223372586610589697", "9223373136366403584"),
        ("sitofp", "4611686293305294849", "4611686568183201792"),
    ] {
        let text = optimize(&format!(
            "
function @known() -> f32 {{
  block ^entry:
    %r = convert {op} f32 i64 {integer}
    return f32 %r
}}"
        ));
        assert!(text.contains(rounded), "{op} {integer} gives {text}");
    }
}
