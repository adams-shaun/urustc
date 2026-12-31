# Behind a test for equality, both numbers are the same. What is computed from one
# is there already from the other.
function @same_product(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %x = binary mul i64 %a, 37
    %same = cmp eq i64 %a, %b
    branch %same, ^yes, ^no

  block ^yes:
    %y = binary mul i64 %b, 37
    %r = binary xor i64 %x, %y
    return i64 %r

  block ^no:
    %z = binary mul i64 %b, 37
    %q = binary xor i64 %x, %z
    return i64 %q
}
# And the test itself is true on one way, however wide the number is that has it.
function @asked_again(%a : i64, %b : i64, %n : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %less = cmp lt i64 %a, %b
    %one = convert zext i32 i1 %less
    branch %less, ^yes, ^no

  block ^yes:
    %m = binary add i32 %n, %one
    return i32 %m

  block ^no:
    %k = binary sub i32 %n, %one
    return i32 %k
}
# A store names what was loaded, so that the copy of both words stays in sight.
function @copy_if(%from : ptr, %to : ptr, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %a = load u32 %from
    %b_at = index i8 %from, 4
    %b = load u32 %b_at
    %same = cmp eq u32 %key, %a
    branch %same, ^copy, ^done

  block ^copy:
    store u32 %a, %to
    %to_b = index i8 %to, 4
    store u32 %b, %to_b
    return i32 1

  block ^done:
    return i32 0
}
function @main() -> i32 [role=entry] {
  slot $from : obj<8x4>
  slot $to : obj<8x4>
  block ^entry:
    %p0 = call i64 @same_product(5, 5)
    %p1 = call i64 @same_product(5, 6)
    %q0 = call i32 @asked_again(1, 2, 10)
    %q1 = call i32 @asked_again(2, 2, 10)
    %from = addr $from
    %to = addr $to
    store u32 7, %from
    %second = index i8 %from, 4
    store u32 9, %second
    %c = call i32 @copy_if(%from, %to, 7)
    %whole = load i64 %to
    %a = cmp eq i64 %p0, 0
    %b = cmp eq i64 %p1, 103
    %d = cmp eq i32 %q0, 11
    %e = cmp eq i32 %q1, 10
    %f = cmp eq i64 %whole, 38654705671
    %ab = binary and i1 %a, %b
    %de = binary and i1 %d, %e
    %abde = binary and i1 %ab, %de
    %all = binary and i1 %abde, %f
    %rc = select i32 %all, 0, 1
    return i32 %rc
}
