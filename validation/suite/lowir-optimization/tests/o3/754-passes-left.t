# The counter of each loop only ends it. Counted down from the number of
# passes, it is compared with zero, which the subtraction already did, and the
# number itself needs no register in the loop.
function @step(%product : i64, %base : i64, %more : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %next = binary mul i64 %product, %base
    %sum = binary add i64 %next, %more
    return i64 %sum
}

function @powers(%base : i64, %times : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %product = phi i64 [^entry: 1, ^round: %then]
    %then = call i64 @step(%product, %base, 7)
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, %times
    branch %again, ^round, ^done

  block ^done:
    return i64 %then
}

# `up < times` is false at once for no passes, so it takes the test in front
# of the loop to count down.
function @guarded(%base : i64, %times : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %some = cmp ne i64 %times, 0
    branch %some, ^round, ^none

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %product = phi i64 [^entry: 1, ^round: %then]
    %then = call i64 @step(%product, %base, 7)
    %up = binary add i64 %at, 1
    %again = cmp ult i64 %up, %times
    branch %again, ^round, ^done

  block ^done:
    return i64 %then

  block ^none:
    return i64 0
}

# A constant bound needs no register, but a comparison of its own.
function @hundred(%base : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %product = phi i64 [^entry: 1, ^round: %then]
    %then = call i64 @step(%product, %base, 7)
    %up = binary add i64 %at, 1
    %again = cmp ult i64 %up, 100
    branch %again, ^round, ^done

  block ^done:
    return i64 %then
}

# Controls: without that test one pass is made for zero, and here the number
# of the round is used.
function @at_least_one(%base : i64, %times : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %product = phi i64 [^entry: 1, ^round: %then]
    %then = call i64 @step(%product, %base, 7)
    %up = binary add i64 %at, 1
    %again = cmp ult i64 %up, %times
    branch %again, ^round, ^done

  block ^done:
    return i64 %then
}

function @mixed_in(%base : i64, %times : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %product = phi i64 [^entry: 1, ^round: %then]
    %then = call i64 @step(%product, %base, %at)
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, %times
    branch %again, ^round, ^done

  block ^done:
    return i64 %then
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @powers(3, 5)
    %b = call i64 @guarded(3, 5)
    %c = call i64 @guarded(3, 0)
    %d = call i64 @at_least_one(3, 0)
    %e = call i64 @at_least_one(3, 5)
    %f = call i64 @mixed_in(3, 5)
    %ab = binary shl i64 %b, 10
    %cd = binary shl i64 %c, 20
    %de = binary shl i64 %d, 30
    %ee = binary shl i64 %e, 40
    %fe = binary shl i64 %f, 50
    %s1 = binary add i64 %a, %ab
    %s2 = binary add i64 %s1, %cd
    %s3 = binary add i64 %s2, %de
    %s4 = binary add i64 %s3, %ee
    %s5 = binary add i64 %s4, %fe
    %g = call i64 @hundred(1)
    %wg = cmp ne i64 %g, 701
    %wh = cmp ne i64 %s5, 340094350372441154
    %wrong = binary or i64 %wg, %wh
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
