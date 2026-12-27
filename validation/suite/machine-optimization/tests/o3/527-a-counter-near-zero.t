# `left` counts down in memory, and zero is where it starts again. It is there
# once in many calls, so the code that counts comes next to the test, and the
# other way goes to the end of the function.
function @wait(%timer : ptr, %again : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %left = load u8 %timer
    %some = cmp ne u8 %left, 0
    branch %some, ^count, ^start

  block ^start:
    %first = load i64 %again
    %more = binary add i64 %first, 1
    store i64 %more, %again
    store u8 5, %timer
    jump ^end

  block ^count:
    %less = binary sub u8 %left, 1
    store u8 %less, %timer
    jump ^end

  block ^end:
    %times = load i64 %again
    %state = load u8 %timer
    %wide = convert zext i64 u8 %state
    %result = binary add i64 %times, %wide
    return i64 %result
}

function @main() -> i64 {
  slot $timer : u8
  slot $again : i64
  block ^entry:
    %timer = addr $timer
    %again = addr $again
    store u8 0, %timer
    store i64 0, %again
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %sum = phi i64 [^entry: 0, ^round: %then]
    %got = call i64 @wait(%timer, %again)
    %then = binary add i64 %sum, %got
    %up = binary add i64 %at, 1
    %more = cmp ne i64 %up, 20
    branch %more, ^round, ^done

  block ^done:
    %wrong = cmp ne i64 %then, 98
    return i64 %wrong
}
