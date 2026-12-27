# The position in a buffer is one variable of the program. The inner loop moves
# it on, and the code around that loop reads it. In SSA form a phi joins the
# two. An engine for WebAssembly gives what phis join one place, so the position
# is in memory in the inner loop too if the function is large. After a counted
# loop it is known from what it was before: no phi outside names a counter of
# the loop.
target wasm32 1

declare function @more(%at : i32) -> i32

function @clear(%data : ptr, %start : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^outer
  block ^outer:
    %from = phi i32 [^entry: %start, ^after: %next]
    %count = call i32 @more(%from)
    jump ^inner
  block ^inner:
    %at = phi i32 [^outer: %from, ^pass: %step]
    %left = phi i32 [^outer: %count, ^pass: %fewer]
    %runs = cmp gt i32 %left, 0
    branch %runs, ^pass, ^after
  block ^pass:
    %place = index u8 %data, %at
    %old = load u8 %place
    %new = binary xor u8 %old, 85
    store u8 %new, %place
    %step = binary add i32 %at, 1
    %fewer = binary sub i32 %left, 1
    jump ^inner
  block ^after:
    %next = phi i32 [^inner: %at]
    %again = cmp lt i32 %next, 1000
    branch %again, ^outer, ^done
  block ^done:
    return i32 %next
}

# The loop is left in two ways. The second tests the counter after its step.
function @until_full(%data : ptr, %start : i32, %size : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^outer
  block ^outer:
    %from = phi i32 [^entry: %start, ^after: %next]
    %count = call i32 @more(%from)
    jump ^inner
  block ^inner:
    %at = phi i32 [^outer: %from, ^pass: %step]
    %left = phi i32 [^outer: %count, ^pass: %fewer]
    %runs = cmp gt i32 %left, 0
    branch %runs, ^pass, ^empty
  block ^pass:
    %place = index u8 %data, %at
    %old = load u8 %place
    %new = binary xor u8 %old, 85
    store u8 %new, %place
    %step = binary add i32 %at, 1
    %fewer = binary sub i32 %left, 1
    %full = cmp eq i32 %step, %size
    branch %full, ^wrap, ^inner
  block ^empty:
    %a = call i32 @more(%left)
    jump ^after
  block ^wrap:
    %b = call i32 @more(%fewer)
    jump ^after
  block ^after:
    %next = phi i32 [^empty: %at, ^wrap: %step]
    %again = cmp lt i32 %next, 1000
    branch %again, ^outer, ^done
  block ^done:
    return i32 %next
}

# No counter tells how many passes this loop makes, so its position goes on.
function @to_the_end(%data : ptr, %start : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^outer
  block ^outer:
    %from = phi i32 [^entry: %start, ^after: %next]
    %count = call i32 @more(%from)
    jump ^inner
  block ^inner:
    %at = phi i32 [^outer: %count, ^inner: %step]
    %place = index u8 %data, %at
    %byte = load u8 %place
    %step = binary add i32 %at, 1
    %some = cmp ne u8 %byte, 0
    branch %some, ^inner, ^after
  block ^after:
    %next = phi i32 [^inner: %step]
    %again = cmp lt i32 %next, 1000
    branch %again, ^outer, ^done
  block ^done:
    return i32 %next
}

# The test of the position is not in each pass. When it leaves the loop, the
# position can be far behind the size.
function @tested_seldom(%data : ptr, %start : i32, %size : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^outer
  block ^outer:
    %from = phi i32 [^entry: %start, ^after: %next]
    %first = call i32 @more(%from)
    jump ^inner
  block ^inner:
    %at = phi i32 [^outer: %first, ^pass: %step]
    %place = index u8 %data, %at
    %byte = load u8 %place
    %odd = binary and u8 %byte, 1
    branch %odd, ^check, ^pass
  block ^check:
    %inside = cmp lt i32 %at, %size
    branch %inside, ^pass, ^after
  block ^pass:
    store u8 7, %place
    %step = binary add i32 %at, 1
    jump ^inner
  block ^after:
    %next = phi i32 [^check: %at]
    %again = cmp lt i32 %next, 1000
    branch %again, ^outer, ^done
  block ^done:
    return i32 %next
}
