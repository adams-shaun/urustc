# A choice between true and false, turned around, chooses between false and true.
# Then only the comparison is left, and it can ask for the opposite itself.
function @unlike(%p : ptr) -> i1 [no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %ne = cmp ne i64 %a, 5
    branch %ne, ^one, ^two

  block ^one:
    jump ^both

  block ^two:
    jump ^both

  block ^both:
    %c = phi i1 [^one: 1, ^two: 0]
    %not = unary not i1 %c
    return i1 %not
}
# Here one of the values is not known.
function @perhaps(%a : i64, %b : i64, %c : i64) -> i1 [no_inline=yes] {
  block ^entry:
    %ne = cmp ne i64 %a, 5
    %less = cmp lt i64 %b, %c
    %r = select i1 %ne, %less, 0
    %not = unary not i1 %r
    return i1 %not
}
function @main() -> i32 [role=entry] {
  slot $n : i64
  block ^entry:
    %n = addr $n
    store i64 5, %n
    %a = call i1 @unlike(%n)
    store i64 6, %n
    %b = call i1 @unlike(%n)
    %c = call i1 @perhaps(5, 1, 2)
    %d = call i1 @perhaps(6, 1, 2)
    %e = call i1 @perhaps(6, 2, 2)
    %nb = unary not i1 %b
    %nd = unary not i1 %d
    %ab = binary and i1 %a, %nb
    %cd = binary and i1 %c, %nd
    %abcd = binary and i1 %ab, %cd
    %all = binary and i1 %abcd, %e
    %rc = select i32 %all, 0, 1
    return i32 %rc
}
