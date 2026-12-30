# The loop moves on before it reads the last field of the element. The read can
# count from the next element, so only one of the two positions is live, and the
# step can overwrite it.
global @pairs : obj<48x8> = {
  i64 3
  i64 4
  i64 5
  i64 6
  i64 7
  i64 8
}
global @seen : i64 = zero
function @scaled_sum(%from : ptr, %end : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^each

  block ^each:
    %at = phi ptr [^entry: %from, ^big: %next, ^small: %next]
    %sum = phi i64 [^entry: 0, ^big: %more, ^small: %less]
    %first = load i64 %at
    %next = index i8 %at, 16
    %is_big = cmp ugt i64 %first, 4
    branch %is_big, ^big, ^small

  block ^big:
    %place = index i8 %at, 8
    %second = load i64 %place
    %product = binary mul i64 %first, %second
    %more = binary add i64 %sum, %product
    %done = cmp eq ptr %next, %end
    branch %done, ^out, ^each

  block ^small:
    %last = index i8 %at, 8
    %other = load i64 %last
    %less = binary sub i64 %sum, %other
    %over = cmp eq ptr %next, %end
    branch %over, ^out, ^each

  block ^out:
    %result = phi i64 [^big: %more, ^small: %less]
    return i64 %result
}

# The current position is handed on, so both are live in any case, and the read
# may as well count from it.
function @last_big(%from : ptr, %end : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    jump ^each

  block ^each:
    %at = phi ptr [^entry: %from, ^on: %next]
    %best = phi ptr [^entry: %from, ^on: %better]
    %next = index i8 %at, 16
    %place = index i8 %at, 8
    %second = load i64 %place
    %is_big = cmp ugt i64 %second, 5
    branch %is_big, ^take, ^on

  block ^take:
    store i64 %second, @seen
    jump ^on

  block ^on:
    %better = phi ptr [^each: %best, ^take: %at]
    %done = cmp eq ptr %next, %end
    branch %done, ^out, ^each

  block ^out:
    return ptr %better
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %from = addr @pairs
    %end = index i8 %from, 48
    %sum = call i64 @scaled_sum(%from, %end)
    %sum_ok = cmp eq i64 %sum, 82
    branch %sum_ok, ^then, ^wrong

  block ^then:
    %best = call ptr @last_big(%from, %end)
    %first = load i64 %best
    %best_ok = cmp eq i64 %first, 7
    branch %best_ok, ^right, ^wrong

  block ^right:
    return i32 0

  block ^wrong:
    return i32 1
}
