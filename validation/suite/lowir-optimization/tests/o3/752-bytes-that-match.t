# The newlines of a text are counted in a word of 32 or 64 bits, one byte at a
# time. Sixteen bytes can be tested together, and an instruction adds up the
# bytes of a vector: the marks of sixteen tests become two sums. The counter
# keeps its width, and no mark is spread to it.
global @text : obj<64x1> = {
  zero 64
}

# The count is chosen by a branch, as `if byte == newline { row += 1 }`.
function @rows(%text : ptr, %length : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %some = cmp ne i64 %length, 0
    branch %some, ^round, ^none

  block ^round:
    %at = phi i64 [^entry: 0, ^next: %up]
    %row = phi u32 [^entry: 1, ^next: %then]
    %place = index u8 %text, %at
    %byte = load u8 %place
    %newline = cmp eq u8 %byte, 10
    branch %newline, ^count, ^next

  block ^count:
    %more = binary add u32 %row, 1
    jump ^next

  block ^next:
    %then = phi u32 [^round: %row, ^count: %more]
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, %length
    branch %again, ^round, ^done

  block ^done:
    return u32 %then

  block ^none:
    return u32 1
}

# Here the result of the test is added.
function @lines(%text : ptr, %length : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %some = cmp ne i64 %length, 0
    branch %some, ^round, ^none

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %count = phi i64 [^entry: 0, ^round: %then]
    %place = index u8 %text, %at
    %byte = load u8 %place
    %newline = cmp eq u8 %byte, 10
    %then = binary add i64 %count, %newline
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, %length
    branch %again, ^round, ^done

  block ^done:
    return i64 %then

  block ^none:
    return i64 0
}

# A control: the running count is stored in every round.
function @numbered(%text : ptr, %length : i64, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %some = cmp ne i64 %length, 0
    branch %some, ^round, ^none

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %count = phi i64 [^entry: 0, ^round: %then]
    %place = index u8 %text, %at
    %byte = load u8 %place
    %newline = cmp eq u8 %byte, 10
    %then = binary add i64 %count, %newline
    store i64 %then, %to
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, %length
    branch %again, ^round, ^done

  block ^done:
    return i64 %then

  block ^none:
    return i64 0
}

function @main() -> i32 [role=entry] {
  slot $last : i64
  block ^entry:
    %text = addr @text
    %last = addr $last
    jump ^fill

  block ^fill:
    %at = phi i64 [^entry: 0, ^fill: %up]
    %place = index u8 %text, %at
    %square = binary mul i64 %at, %at
    %low = binary and i64 %square, 15
    %byte = convert trunc u8 i64 %low
    %ten = binary add u8 %byte, 1
    store u8 %ten, %place
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, 64
    branch %again, ^fill, ^count

  block ^count:
    %rows = call u32 @rows(%text, 61)
    %inside = index u8 %text, 3
    %lines = call i64 @lines(%inside, 47)
    %numbered = call i64 @numbered(%inside, 47, %last)
    %wide = convert zext i64 u32 %rows
    %high = binary mul i64 %wide, 10000
    %middle = binary mul i64 %lines, 100
    %sum = binary add i64 %high, %middle
    %all = binary add i64 %sum, %numbered
    %wrong = cmp ne i64 %all, 161212
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
