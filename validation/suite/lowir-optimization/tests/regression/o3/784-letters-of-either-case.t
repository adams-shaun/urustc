# The codes of `a` to `z` and of `A` to `Z` differ in one bit, so one test of the
# byte with that bit set is enough for both, also if they are two branches or if
# a third range is tested between them.
function @letter(%b : u8, %out : ptr) -> void [no_inline=yes] {
  block ^entry:
    %l = binary sub u8 %b, 97
    %lower = cmp ule u8 %l, 25
    branch %lower, ^yes, ^more
  block ^more:
    %u = binary sub u8 %b, 65
    %upper = cmp ule u8 %u, 25
    branch %upper, ^yes, ^no
  block ^yes:
    store i32 1, %out
    jump ^no
  block ^no:
    return void
}

# The block that tests a digit or an upper case letter.
function @word(%b : u8, %out : ptr) -> void [no_inline=yes] {
  block ^entry:
    %l = binary sub u8 %b, 97
    %lower = cmp ule u8 %l, 25
    branch %lower, ^yes, ^more
  block ^more:
    %d = binary sub u8 %b, 48
    %digit = cmp ule u8 %d, 9
    %one = convert trunc i1 i64 %digit
    %u = binary sub u8 %b, 65
    %upper = cmp ule u8 %u, 25
    %two = convert trunc i1 i64 %upper
    %either = binary or i1 %one, %two
    branch %either, ^yes, ^no
  block ^yes:
    store i32 1, %out
    jump ^no
  block ^no:
    return void
}

# This block also counts what gets there. A capital letter does.
function @counted(%b : u8, %out : ptr, %count : ptr) -> void [no_inline=yes] {
  block ^entry:
    %l = binary sub u8 %b, 97
    %lower = cmp ule u8 %l, 25
    branch %lower, ^yes, ^more
  block ^more:
    %n = load i32 %count
    %n1 = binary add i32 %n, 1
    store i32 %n1, %count
    %d = binary sub u8 %b, 48
    %digit = cmp ule u8 %d, 9
    %one = convert trunc i1 i64 %digit
    %u = binary sub u8 %b, 65
    %upper = cmp ule u8 %u, 25
    %two = convert trunc i1 i64 %upper
    %either = binary or i1 %one, %two
    branch %either, ^yes, ^no
  block ^yes:
    store i32 1, %out
    jump ^no
  block ^no:
    return void
}

# The first range is longer than the second one and goes on where the bit is clear
# again.
function @crossing(%b : u8, %out : ptr) -> void [no_inline=yes] {
  block ^entry:
    %l = binary sub u8 %b, 97
    %lower = cmp ule u8 %l, 33
    branch %lower, ^yes, ^more
  block ^more:
    %u = binary sub u8 %b, 65
    %upper = cmp ule u8 %u, 25
    branch %upper, ^yes, ^no
  block ^yes:
    store i32 1, %out
    jump ^no
  block ^no:
    return void
}

function @main() -> i32 {
  slot $count : i32
  slot $out : i32
  block ^entry:
    %c = addr $count
    %o = addr $out
    store i32 0, %c
    jump ^loop
  block ^loop:
    %i = phi i32 [^entry: 0, ^loop: %next]
    %sum = phi i32 [^entry: 0, ^loop: %new]
    %b = convert trunc u8 i32 %i
    store i32 0, %o
    call void @letter(%b, %o)
    %x = load i32 %o
    store i32 0, %o
    call void @word(%b, %o)
    %y = load i32 %o
    store i32 0, %o
    call void @counted(%b, %o, %c)
    %z = load i32 %o
    store i32 0, %o
    call void @crossing(%b, %o)
    %w = load i32 %o
    %k = binary add i32 %i, 1
    %ys = binary shl i32 %y, 1
    %zs = binary shl i32 %z, 2
    %ws = binary shl i32 %w, 3
    %a1 = binary or i32 %x, %ys
    %a2 = binary or i32 %a1, %zs
    %a3 = binary or i32 %a2, %ws
    %p = binary mul i32 %a3, %k
    %s31 = binary mul i32 %sum, 31
    %new = binary add i32 %s31, %p
    %next = binary add i32 %i, 1
    %again = cmp ult i32 %next, 256
    branch %again, ^loop, ^done
  block ^done:
    %counted = load i32 %c
    %count_ok = cmp eq i32 %counted, 230
    branch %count_ok, ^hash, ^bad
  block ^hash:
    %ok = cmp eq i32 %new, -266826248
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
