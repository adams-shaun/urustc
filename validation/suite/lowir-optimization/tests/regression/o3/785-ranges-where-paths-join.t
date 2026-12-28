# On each path to `join` a branch says what `n` is at most there. So `k` is below
# nine, and the index needs no test.
function @joined(%n : i64, %data : ptr, %count : ptr) -> u8 [no_inline=yes] {
  block ^entry:
    %few = cmp ult i64 %n, 8
    branch %few, ^join, ^many
  block ^many:
    store i32 1, %count
    jump ^join
  block ^join:
    %k = phi i64 [^entry: %n, ^many: 8]
    %inside = cmp ult i64 %k, 16
    branch %inside, ^read, ^outside
  block ^read:
    %at = index i8 %data, %k
    %byte = load u8 %at
    return u8 %byte
  block ^outside:
    return u8 255
}

# Nothing bounds `n` on the way over `many`.
function @open(%n : i64, %data : ptr, %count : ptr) -> u8 [no_inline=yes] {
  block ^entry:
    %few = cmp ult i64 %n, 8
    branch %few, ^join, ^many
  block ^many:
    store i32 1, %count
    %half = binary ushr i64 %n, 1
    jump ^join
  block ^join:
    %k = phi i64 [^entry: %n, ^many: %half]
    %inside = cmp ult i64 %k, 16
    branch %inside, ^read, ^outside
  block ^read:
    %at = index i8 %data, %k
    %byte = load u8 %at
    return u8 %byte
  block ^outside:
    return u8 255
}

# A number below eight as a signed one may be below zero.
function @signed(%n : i64, %data : ptr, %count : ptr) -> u8 [no_inline=yes] {
  block ^entry:
    %few = cmp lt i64 %n, 8
    branch %few, ^join, ^many
  block ^many:
    store i32 1, %count
    jump ^join
  block ^join:
    %k = phi i64 [^entry: %n, ^many: 8]
    %inside = cmp ult i64 %k, 16
    branch %inside, ^read, ^outside
  block ^read:
    %at = index i8 %data, %k
    %byte = load u8 %at
    return u8 %byte
  block ^outside:
    return u8 255
}

# The sum is below 13 and has no bit that the mask clears.
function @sum(%n : i64, %count : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %few = cmp ult i64 %n, 8
    branch %few, ^join, ^many
  block ^many:
    store i32 1, %count
    jump ^join
  block ^join:
    %k = phi i64 [^entry: %n, ^many: 8]
    %s = binary add i64 %k, 4
    %low = binary and i64 %s, 15
    return i64 %low
}

# The difference can be below zero, so the mask has something to clear.
function @difference(%n : i64, %count : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %few = cmp ult i64 %n, 8
    branch %few, ^join, ^many
  block ^many:
    store i32 1, %count
    jump ^join
  block ^join:
    %k = phi i64 [^entry: %n, ^many: 8]
    %s = binary sub i64 %k, 4
    %low = binary and i64 %s, 15
    return i64 %low
}

# What is left without the low bits. One mask gives it.
function @whole(%n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %rest = binary and i64 %n, 7
    %whole = binary sub i64 %n, %rest
    return i64 %whole
}

# There are at most eight bytes, and the loop takes eight in a round.
function @once(%n : i64, %data : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %k = binary and i64 %n, 7
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi i64 [^entry: 0, ^loop: %new]
    %at = index i8 %data, %i
    %word = load i64 %at
    %new = binary add i64 %sum, %word
    %next = binary add i64 %i, 8
    %more = cmp ult i64 %next, %k
    branch %more, ^loop, ^done
  block ^done:
    return i64 %new
}

# Here there can be a second round.
function @twice(%n : i64, %data : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %k = binary and i64 %n, 15
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi i64 [^entry: 0, ^loop: %new]
    %at = index i8 %data, %i
    %word = load i64 %at
    %new = binary add i64 %sum, %word
    %next = binary add i64 %i, 8
    %more = cmp ult i64 %next, %k
    branch %more, ^loop, ^done
  block ^done:
    return i64 %new
}

function @main() -> i32 {
  slot $data : obj<32x8>
  slot $count : i32
  block ^entry:
    %d = addr $data
    %c = addr $count
    jump ^fill
  block ^fill:
    %i = phi i64 [^entry: 0, ^fill: %i1]
    %at = index i8 %d, %i
    %b = convert trunc u8 i64 %i
    store u8 %b, %at
    %i1 = binary add i64 %i, 1
    %filling = cmp ult i64 %i1, 32
    branch %filling, ^fill, ^loop
  block ^loop:
    %n = phi i64 [^fill: 0, ^loop: %n1]
    %h = phi i64 [^fill: 7, ^loop: %h8]
    %less = binary sub i64 %n, 3
    %r1 = call u8 @joined(%n, %d, %c)
    %r2 = call u8 @open(%n, %d, %c)
    %r3 = call u8 @signed(%less, %d, %c)
    %r4 = call i64 @sum(%n, %c)
    %r5 = call i64 @difference(%n, %c)
    %r6 = call i64 @whole(%n)
    %r7 = call i64 @once(%n, %d)
    %r8 = call i64 @twice(%n, %d)
    %w1 = convert zext i64 u8 %r1
    %w2 = convert zext i64 u8 %r2
    %w3 = convert zext i64 u8 %r3
    %m1 = binary mul i64 %h, 31
    %h1 = binary add i64 %m1, %w1
    %m2 = binary mul i64 %h1, 31
    %h2 = binary add i64 %m2, %w2
    %m3 = binary mul i64 %h2, 31
    %h3 = binary add i64 %m3, %w3
    %m4 = binary mul i64 %h3, 31
    %h4 = binary add i64 %m4, %r4
    %m5 = binary mul i64 %h4, 31
    %h5 = binary add i64 %m5, %r5
    %m6 = binary mul i64 %h5, 31
    %h6 = binary add i64 %m6, %r6
    %m7 = binary mul i64 %h6, 31
    %h7 = binary add i64 %m7, %r7
    %m8 = binary mul i64 %h7, 31
    %h8 = binary add i64 %m8, %r8
    %n1 = binary add i64 %n, 1
    %again = cmp ult i64 %n1, 40
    branch %again, ^loop, ^done
  block ^done:
    %ok = cmp eq i64 %h8, -8852558520269989518
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
