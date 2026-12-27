# An address has 32 bits here, and so has the counter. A counter of 64 bits
# would only be cut to its lower half for each use.
target wasm32 1

function @total(%numbers : ptr, %size : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %at = phi i32 [^entry: 0, ^more: %next]
    %sum = phi i32 [^entry: 0, ^more: %added]
    %inside = cmp lt i32 %at, %size
    branch %inside, ^more, ^done
  block ^more:
    %place = index inbounds i32 %numbers, %at
    %number = load i32 %place
    %added = binary add i32 %sum, %number
    %next = binary add nowrap i32 %at, 1
    jump ^head
  block ^done:
    return i32 %sum
}
