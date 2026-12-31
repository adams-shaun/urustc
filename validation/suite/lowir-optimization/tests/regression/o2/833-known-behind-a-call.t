# The flag is known on each way from its test. What a way hands to the join is
# known as well. If the way calls something, a constant needs no place meanwhile.
function @note(%x : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %r = binary mul i32 %x, 3
    return i32 %r
}
function @hands_it_on(%a : i32, %b : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %less = cmp lt i32 %a, %b
    %flag = convert zext i32 i1 %less
    branch %less, ^yes, ^no

  block ^yes:
    %x = call i32 @note(%a)
    jump ^both

  block ^no:
    %y = call i32 @note(%b)
    jump ^both

  block ^both:
    %known = phi i32 [^yes: %flag, ^no: %flag]
    %n = phi i32 [^yes: %x, ^no: %y]
    %r = binary add i32 %known, %n
    return i32 %r
}
# Only one of the two ways follows from the test: the other one is reached from
# elsewhere, too, and there the flag can have either value.
function @not_on_both(%a : i32, %b : i32, %skip : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %less = cmp lt i32 %a, %b
    %flag = convert zext i32 i1 %less
    %s = cmp ne i32 %skip, 0
    branch %s, ^other, ^test

  block ^test:
    branch %less, ^yes, ^other

  block ^yes:
    %x = call i32 @note(%a)
    jump ^both

  block ^other:
    %y = call i32 @note(%b)
    jump ^both

  block ^both:
    %f = phi i32 [^yes: %flag, ^other: %flag]
    %n = phi i32 [^yes: %x, ^other: %y]
    %r = binary add i32 %f, %n
    return i32 %r
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i32 @hands_it_on(1, 2)
    %b = call i32 @hands_it_on(2, 2)
    %c = call i32 @not_on_both(1, 2, 0)
    %d = call i32 @not_on_both(1, 2, 1)
    %e = call i32 @not_on_both(4, 2, 1)
    %a1 = cmp eq i32 %a, 4
    %b1 = cmp eq i32 %b, 6
    %c1 = cmp eq i32 %c, 4
    %d1 = cmp eq i32 %d, 7
    %e1 = cmp eq i32 %e, 6
    %ab = binary and i1 %a1, %b1
    %cd = binary and i1 %c1, %d1
    %abcd = binary and i1 %ab, %cd
    %all = binary and i1 %abcd, %e1
    %rc = select i32 %all, 0, 1
    return i32 %rc
}
