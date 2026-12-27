# The values that go round these loops start as constants, and every test
# in a loop asks about them only. So each loop always takes the same way.

# Where the lowest bit of 224 is: at 5.
function @field(%x : u8) -> u8 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %at = phi u8 [^entry: 0, ^round: %next]
    %up = binary add u8 %at, 1
    %inside = cmp ult u8 %at, 8
    %shift = select u8 %inside, %at, 0
    %next = select u8 %inside, %up, %at
    %bit = binary shl u8 1, %shift
    %set = binary and u8 %bit, 224
    branch %set, ^done, ^round

  block ^done:
    %bits = binary and u8 %x, 224
    %low = binary ushr u8 %bits, %shift
    return u8 %low
}

# Halve an even number, and take an odd one times 3 plus 1. From 27 it takes
# 111 steps to come to 1, by two ways through the loop.
function @steps_from_27() -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %number = phi i64 [^entry: 27, ^even: %half, ^odd: %larger]
    %steps = phi i64 [^entry: 0, ^even: %one_more, ^odd: %one_more]
    %one_more = binary add i64 %steps, 1
    %end = cmp eq i64 %number, 1
    branch %end, ^done, ^step

  block ^step:
    %low = binary and i64 %number, 1
    branch %low, ^odd, ^even

  block ^even:
    %half = binary ushr i64 %number, 1
    jump ^test

  block ^odd:
    %times = binary mul i64 %number, 3
    %larger = binary add i64 %times, 1
    jump ^test

  block ^done:
    return i64 %steps
}

# Two values change places 101 times. Neither is a constant, but which one
# ends up in front is known.
function @after_101_turns(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^turn

  block ^turn:
    %n = phi i64 [^entry: 0, ^turn: %n_next]
    %front = phi i64 [^entry: %x, ^turn: %back]
    %back = phi i64 [^entry: %y, ^turn: %front]
    %n_next = binary add i64 %n, 1
    %more = cmp ult i64 %n_next, 102
    branch %more, ^turn, ^done

  block ^done:
    return i64 %front
}

# Two ways out: the loop finds that 91 is 7 times 13 before it runs out of
# numbers to try.
function @least_factor() -> i64 [no_inline=yes] {
  block ^entry:
    jump ^try

  block ^try:
    %by = phi i64 [^entry: 2, ^next: %by_next]
    %rest = binary umod i64 91, %by
    %divides = cmp eq i64 %rest, 0
    branch %divides, ^out, ^next

  block ^next:
    %by_next = binary add i64 %by, 1
    %square = binary mul i64 %by_next, %by_next
    %past = cmp ugt i64 %square, 91
    branch %past, ^out, ^try

  block ^out:
    %found = phi i64 [^try: %by, ^next: 91]
    return i64 %found
}

# A control: the parameter decides when this loop ends.
function @root(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^try

  block ^try:
    %n = phi i64 [^entry: 0, ^try: %up]
    %up = binary add i64 %n, 1
    %square = binary mul i64 %up, %up
    %fits = cmp ule i64 %square, %x
    branch %fits, ^try, ^done

  block ^done:
    return i64 %n
}

# A control: the loop asks about constants only, but the program sees each
# of its rounds.
global @seen : i64 = 0

function @shown() -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %n = phi i64 [^entry: 40, ^round: %rest]
    %old = load volatile i64 @seen
    %new = binary add i64 %old, %n
    store volatile i64 %new, @seen
    %rest = binary ushr i64 %n, 1
    branch %rest, ^round, ^done

  block ^done:
    return i64 %n
}

# A control: the number goes back and forth and never comes to 7. Nobody
# calls this function, but it may not end where it is called.
function @without_end() -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %n = phi i64 [^entry: 2, ^round: %other]
    %other = binary xor i64 %n, 1
    %seven = cmp eq i64 %n, 7
    branch %seven, ^done, ^round

  block ^done:
    return i64 %n
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %field = call u8 @field(183)
    %a = cmp ne u8 %field, 5
    %steps = call i64 @steps_from_27()
    %b = cmp ne i64 %steps, 111
    %front = call i64 @after_101_turns(3, 4)
    %c = cmp ne i64 %front, 4
    %factor = call i64 @least_factor()
    %d = cmp ne i64 %factor, 7
    %root = call i64 @root(50)
    %e = cmp ne i64 %root, 7
    %last = call i64 @shown()
    %f = cmp ne i64 %last, 1
    %sum = load volatile i64 @seen
    %g = cmp ne i64 %sum, 78
    %ab = binary or i64 %a, %b
    %cd = binary or i64 %c, %d
    %ef = binary or i64 %e, %f
    %abcd = binary or i64 %ab, %cd
    %efg = binary or i64 %ef, %g
    %wrong = binary or i64 %abcd, %efg
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
