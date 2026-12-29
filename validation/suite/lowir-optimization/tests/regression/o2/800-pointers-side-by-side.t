# An insertion sort moves every larger number up by one place. It keeps a
# pointer to the free place and one to the number below, and in each round the
# second becomes the first. They are always one number apart.
function @insert(%first : ptr, %last : ptr) -> void [no_inline=yes] {
  block ^entry:
    %x = load i32 %last
    %start = index i32 %last, -1
    jump ^test
  block ^test:
    %free = phi ptr [^entry: %last, ^move: %below]
    %below = phi ptr [^entry: %start, ^move: %lower]
    %y = load i32 %below
    %larger = cmp lt i32 %x, %y
    branch %larger, ^move, ^place
  block ^move:
    store i32 %y, %free
    %lower = index i32 %below, -1
    %more = cmp uge ptr %lower, %first
    branch %more, ^test, ^bottom
  block ^bottom:
    store i32 %x, %below
    return void
  block ^place:
    store i32 %x, %free
    return void
}

# The two pointers begin one number apart, but one moves by two numbers.
function @apart(%from : ptr, %to : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %second = index i32 %from, 1
    jump ^loop
  block ^loop:
    %slow = phi ptr [^entry: %from, ^loop: %slow2]
    %fast = phi ptr [^entry: %second, ^loop: %fast2]
    %sum = phi i32 [^entry: 0, ^loop: %sum2]
    %a = load i32 %slow
    %b = load i32 %fast
    %m = binary mul i32 %a, %b
    %sum2 = binary add i32 %sum, %m
    %slow2 = index i32 %slow, 1
    %fast2 = index i32 %fast, 2
    %more = cmp ult ptr %fast2, %to
    branch %more, ^loop, ^done
  block ^done:
    return i32 %sum2
}

global @numbers : obj<24x4> [binding=internal] = {
  i32 2
  i32 5
  i32 7
  i32 9
  i32 3
  i32 1
}

function @main() -> i32 {
  block ^entry:
    %n = addr @numbers
    %fifth = index i32 %n, 4
    %sixth = index i32 %n, 5
    %end = index i32 %n, 6
    call void @insert(%n, %fifth)
    call void @insert(%n, %sixth)
    jump ^read
  block ^read:
    %i = phi i64 [^entry: 0, ^read: %next]
    %h = phi i64 [^entry: 0, ^read: %h2]
    %at = index i32 %n, %i
    %v = load i32 %at
    %w = convert sext i64 i32 %v
    %t = binary mul i64 %h, 10
    %h2 = binary add i64 %t, %w
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 6
    branch %more, ^read, ^check
  block ^check:
    %sorted = cmp eq i64 %h2, 123579
    branch %sorted, ^sums, ^bad
  block ^sums:
    %s = call i32 @apart(%n, %end)
    %ok = cmp eq i32 %s, 39
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
