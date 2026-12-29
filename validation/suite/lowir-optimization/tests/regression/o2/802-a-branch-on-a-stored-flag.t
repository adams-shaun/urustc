# A flag is a byte in memory, and a truncation to one bit keeps its lowest bit.
# The branch needs no register for that bit: a machine tests a bit of a byte in
# memory.
function @one_flag(%flag : ptr, %count : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %byte = load u8 %flag
    %set = convert trunc i1 u8 %byte
    branch %set, ^yes, ^no
  block ^yes:
    %n = load i64 %count
    %m = binary add i64 %n, 1
    store i64 %m, %count
    return i64 %m
  block ^no:
    store u8 1, %flag
    return i64 0
}

# The bit is stored as well, so it is needed as a number of its own.
function @kept(%flags : i32, %out : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %set = convert trunc i1 i32 %flags
    store i1 %set, %out
    branch %set, ^yes, ^no
  block ^yes:
    %n = load i64 %out
    return i64 %n
  block ^no:
    store i64 9, %out
    return i64 0
}

function @main() -> i32 {
  slot $flag : i8
  slot $count : i64

  block ^entry:
    %flag = addr $flag
    %count = addr $count
    store i8 6, %flag
    store i64 4, %count
    %a = call i64 @one_flag(%flag, %count)
    %b = call i64 @one_flag(%flag, %count)
    store i64 0, %count
    %c = call i64 @kept(6, %count)
    store i64 0, %count
    %d = call i64 @kept(7, %count)
    %b1 = binary xor i64 %b, 5
    %d1 = binary xor i64 %d, 1
    %o1 = binary or i64 %a, %b1
    %o2 = binary or i64 %c, %d1
    %o3 = binary or i64 %o1, %o2
    %ok = cmp eq i64 %o3, 0
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
