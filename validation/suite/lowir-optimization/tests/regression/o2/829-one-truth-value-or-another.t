# `a || b` asks for `a` and has the answer if it is true. With both values at hand,
# their OR needs no choice.
function @either(%a : i32, %b : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %x = cmp lt i32 %a, 5
    %y = cmp gt i32 %b, 7
    %r = select i1 %x, %x, %y
    %n = convert zext i32 i1 %r
    return i32 %n
}
# `a && b` in the same way, where the first value is 0 or 1 in a wider type.
function @both(%a : i32, %b : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %x = cmp lt i32 %a, 5
    %wide = convert zext i32 i1 %x
    %y = cmp gt i32 %b, 7
    %also = convert zext i32 i1 %y
    %r = select i32 %x, %also, %wide
    return i32 %r
}
# The branch asks for the opposite of the value that the way without %b has.
function @neither(%a : i32, %p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %x = cmp lt i32 %a, 5
    %wide = convert zext i32 i1 %x
    %not = cmp eq i32 %wide, 0
    branch %not, ^other, ^done

  block ^other:
    %y = cmp gt i32 %a, 7
    %also = convert zext i32 i1 %y
    jump ^done

  block ^done:
    %r = phi i32 [^entry: %wide, ^other: %also]
    return i32 %r
}
# One of the numbers can be 2, so this is a choice.
function @more(%a : i32, %b : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %x = cmp lt i32 %a, 5
    %wide = convert zext i32 i1 %x
    %y = cmp gt i32 %b, 7
    %z = convert zext i32 i1 %y
    %two = binary add i32 %z, 1
    %r = select i32 %x, %two, %wide
    return i32 %r
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %e0 = call i32 @either(5, 7)
    %e1 = call i32 @either(4, 7)
    %e2 = call i32 @either(5, 8)
    %b0 = call i32 @both(4, 7)
    %b1 = call i32 @both(5, 8)
    %b2 = call i32 @both(4, 8)
    %n0 = call i32 @neither(4, 0)
    %n1 = call i32 @neither(6, 0)
    %n2 = call i32 @neither(8, 0)
    %m0 = call i32 @more(4, 8)
    %m1 = call i32 @more(5, 8)
    %s1 = binary mul i32 %e1, 2
    %s2 = binary mul i32 %e2, 4
    %s3 = binary mul i32 %b0, 8
    %s4 = binary mul i32 %b1, 16
    %s5 = binary mul i32 %b2, 32
    %s6 = binary mul i32 %n0, 64
    %s7 = binary mul i32 %n1, 128
    %s8 = binary mul i32 %n2, 256
    %s9 = binary mul i32 %m0, 512
    %s10 = binary mul i32 %m1, 2048
    %t1 = binary add i32 %e0, %s1
    %t2 = binary add i32 %t1, %s2
    %t3 = binary add i32 %t2, %s3
    %t4 = binary add i32 %t3, %s4
    %t5 = binary add i32 %t4, %s5
    %t6 = binary add i32 %t5, %s6
    %t7 = binary add i32 %t6, %s7
    %t8 = binary add i32 %t7, %s8
    %t9 = binary add i32 %t8, %s9
    %t10 = binary add i32 %t9, %s10
    %ok = cmp eq i32 %t10, 1382
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
