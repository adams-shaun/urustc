# `pick` asks two things about one pair of numbers: whether they are equal and
# which one is smaller. SETcc and MOVZX leave the flags alone, so one CMP
# answers both. In `between` a number changes in between and needs its own.
function @pick(%a : i64, %b : i64, %later : i1) -> i64 [no_inline=yes] {
  block ^entry:
    %less = cmp ult i64 %a, %b
    %first = convert trunc i1 i64 %less
    %same = cmp eq i64 %a, %b
    %r = select i64 %same, %later, %first
    return i64 %r
}
function @between(%a : i64, %b : i64, %later : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %less = cmp ult i64 %a, %b
    %next = binary add i64 %a, 1
    %same = cmp eq i64 %next, %b
    %r = select i64 %same, %later, %less
    return i64 %r
}

# The register of a comparison's result holds 0 or 1, so one XOR negates it.
# Nothing is known about the upper bits of an argument.
function @other_side(%a : i64, %b : i64, %at : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %less = cmp ult i64 %a, %b
    %truth = convert trunc i1 i64 %less
    %not = unary not i1 %truth
    %i = convert zext i64 i1 %not
    %j = convert zext i64 i1 %truth
    %p = index i64 %at, %i
    %q = index i64 %at, %j
    %x = load i64 %p
    %y = load i64 %q
    %d = binary sub i64 %x, %y
    return i64 %d
}
function @negate(%a : i1) -> i64 [no_inline=yes] {
  block ^entry:
    %not = unary not i1 %a
    %i = convert zext i64 i1 %not
    return i64 %i
}

global @two : obj<16x8> [binding=internal] = {
  i64 40
  i64 2
}

function @main() -> i32 {
  block ^entry:
    %two = addr @two
    %a = call i64 @pick(3, 5, 0)
    %b = call i64 @pick(5, 3, 1)
    %c = call i64 @pick(4, 4, 1)
    %d = call i64 @between(3, 4, 0)
    %e = call i64 @between(3, 9, 0)
    %f = call i64 @other_side(1, 2, %two)
    %g = call i64 @other_side(2, 1, %two)
    %h = call i64 @negate(0)
    %i = call i64 @negate(1)
    %s1 = binary mul i64 %a, 2
    %s2 = binary add i64 %s1, %b
    %s3 = binary mul i64 %s2, 2
    %s4 = binary add i64 %s3, %c
    %s5 = binary mul i64 %s4, 2
    %s6 = binary add i64 %s5, %d
    %s7 = binary mul i64 %s6, 2
    %s8 = binary add i64 %s7, %e
    %s9 = binary mul i64 %s8, 2
    %t1 = binary add i64 %s9, %h
    %t2 = binary mul i64 %t1, 2
    %t3 = binary add i64 %t2, %i
    %t4 = binary mul i64 %f, 3
    %t5 = binary add i64 %t4, %g
    %ok = cmp eq i64 %t3, 86
    branch %ok, ^then, ^bad
  block ^then:
    %ok2 = cmp eq i64 %t5, 76
    branch %ok2, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
