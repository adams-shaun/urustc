# An exact product keeps every bit of the operands as unsigned numbers. In
# `i64` it can be past the signed range, so `nowrap` is another statement.
function @bytes(%count : i64, %rows : u32, %both : i64) -> i64 {
  block ^entry:
    %size = binary mul exact i64 %count, 12
    %narrow = binary mul exact u32 %rows, 5
    %small = binary mul nowrap exact i64 %both, 3
    %wide = convert zext i64 u32 %narrow
    %sum = binary add i64 %size, %wide
    %all = binary xor i64 %sum, %small
    return i64 %all
}

function @main() -> i32 {
  block ^entry:
    %r = call i64 @bytes(1152921504606846976, 800000000, 7)
    %wrong = cmp ne i64 %r, -4611686014427387883
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
