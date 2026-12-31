use super::{body_of, optimize, parse_program};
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
/// step through an `f64`.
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

#[test]
fn two_phi_cheap_alu_diamond_forms_selects_on_x86_64_only_when_safe() {
    let source = r#"
function @two_phi_two_alu_steps(%cond : i1, %a : i64, %b : i64, %m : i64) -> i64 [no_inline=yes] {
  block ^entry:
    branch %cond, ^then, ^else
  block ^then:
    %a1 = binary ushr i64 %a, 1
    %b1 = binary add i64 %b, %m
    jump ^join
  block ^else:
    %a2 = binary and i64 %a, %m
    %b2 = binary sub i64 %b, 3
    jump ^join
  block ^join:
    %ra = phi i64 [^then: %a1, ^else: %a2]
    %rb = phi i64 [^then: %b1, ^else: %b2]
    %out = binary xor i64 %ra, %rb
    return i64 %out
}

function @two_phi_with_load(%cond : i1, %p : ptr [alias=readonly, object_bytes=8], %q : ptr [alias=readonly, object_bytes=8], %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    branch %cond, ^then, ^else
  block ^then:
    %a1 = load i64 %p
    %b1 = binary add i64 %b, 1
    jump ^join
  block ^else:
    %a2 = load i64 %q
    %b2 = binary sub i64 %b, 1
    jump ^join
  block ^join:
    %ra = phi i64 [^then: %a1, ^else: %a2]
    %rb = phi i64 [^then: %b1, ^else: %b2]
    %out = binary xor i64 %ra, %rb
    return i64 %out
}

function @two_phi_with_mul(%cond : i1, %a : i64, %b : i64, %m : i64) -> i64 [no_inline=yes] {
  block ^entry:
    branch %cond, ^then, ^else
  block ^then:
    %a1 = binary mul i64 %a, %m
    %b1 = binary add i64 %b, 1
    jump ^join
  block ^else:
    %a2 = binary and i64 %a, %m
    %b2 = binary sub i64 %b, 1
    jump ^join
  block ^join:
    %ra = phi i64 [^then: %a1, ^else: %a2]
    %rb = phi i64 [^then: %b1, ^else: %b2]
    %out = binary xor i64 %ra, %rb
    return i64 %out
}

function @two_phi_predicted_branch(%cond : i1, %a : i64, %b : i64, %m : i64) -> i64 [no_inline=yes] {
  block ^entry:
    branch likely %cond, ^then, ^else
  block ^then:
    %a1 = binary add i64 %a, 1
    %b1 = binary xor i64 %b, %m
    jump ^join
  block ^else:
    %a2 = binary sub i64 %a, 1
    %b2 = binary or i64 %b, %m
    jump ^join
  block ^join:
    %ra = phi i64 [^then: %a1, ^else: %a2]
    %rb = phi i64 [^then: %b1, ^else: %b2]
    %out = binary add i64 %ra, %rb
    return i64 %out
}
"#;
    let output = optimize(source);

    let alu = body_of(&output, "two_phi_two_alu_steps");
    assert!(
        !alu.contains("branch ") && alu.matches("select i64").count() == 2,
        "expected 2-phi cheap ALU diamond to collapse into 2 cmov selects:\n{alu}"
    );

    for kept_branch in [
        "two_phi_with_load",
        "two_phi_with_mul",
        "two_phi_predicted_branch",
    ] {
        let body = body_of(&output, kept_branch);
        assert!(
            body.contains("branch ") && !body.contains("select i64"),
            "expected @{kept_branch} to retain its branch instead of speculating:\n{body}"
        );
    }
}
