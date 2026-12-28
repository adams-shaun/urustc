# An optional object of five fields is taken, or its default in its place. The
# default is written in pieces of eight bytes that begin between the
# eightbytes, and the option holds the object behind a tag. Each field is a
# value of its own all the same.
global @table : obj<40x4> = {
  u32 3
  u32 4
  u32 5
  u32 6
  u32 7
  u32 8
  u32 9
  u32 10
  u32 11
  u32 12
}

function @range(%p : ptr) -> i64 [no_inline=yes] {
  slot $option : obj<24x4>
  slot $taken : obj<20x4>

  block ^entry:
    %none = cmp eq ptr %p, 0
    branch %none, ^empty, ^full

  block ^empty:
    store u32 0, $option
    jump ^test

  block ^full:
    store u32 1, $option
    %option = addr $option
    %inside = index inbounds u8 %option, 4
    copyobj 20x4 %p, %inside
    jump ^test

  block ^test:
    %tag = load u32 $option
    %some = cmp eq u32 %tag, 1
    branch %some, ^take, ^default

  block ^default:
    store u32 0, $taken
    %start = addr $taken
    %first = index inbounds u8 %start, 4
    store i64 0, %first
    %last = index inbounds u8 %start, 12
    store i64 4294967298, %last
    jump ^use

  block ^take:
    %full = addr $option
    %object = index inbounds u8 %full, 4
    %to = addr $taken
    copyobj 20x4 %object, %to
    jump ^use

  block ^use:
    %taken = addr $taken
    %at = index inbounds u8 %taken, 12
    %from = load u32 %at
    %after = index inbounds u8 %taken, 16
    %end = load u32 %after
    %more = binary mul u32 %from, 100
    %sum = binary add u32 %more, %end
    %wide = convert zext i64 u32 %sum
    return i64 %wide
}

# Here the last piece is a value that comes in whole, and is read whole too.
function @given(%p : ptr, %v : i64) -> i64 [no_inline=yes] {
  slot $option : obj<24x4>
  slot $taken : obj<20x4>

  block ^entry:
    %none = cmp eq ptr %p, 0
    branch %none, ^empty, ^full

  block ^empty:
    store u32 0, $option
    jump ^test

  block ^full:
    store u32 1, $option
    %option = addr $option
    %inside = index inbounds u8 %option, 4
    copyobj 20x4 %p, %inside
    jump ^test

  block ^test:
    %tag = load u32 $option
    %some = cmp eq u32 %tag, 1
    branch %some, ^take, ^default

  block ^default:
    store u32 0, $taken
    %start = addr $taken
    %first = index inbounds u8 %start, 4
    store i64 0, %first
    %last = index inbounds u8 %start, 12
    store i64 %v, %last
    jump ^use

  block ^take:
    %full = addr $option
    %object = index inbounds u8 %full, 4
    %to = addr $taken
    copyobj 20x4 %object, %to
    jump ^use

  block ^use:
    %taken = addr $taken
    %at = index inbounds u8 %taken, 12
    %from = load u32 %at
    %after = index inbounds u8 %taken, 16
    %end = load u32 %after
    %more = binary mul u32 %from, 100
    %sum = binary add u32 %more, %end
    %wide = convert zext i64 u32 %sum
    %whole = load i64 %at
    %result = binary xor i64 %wide, %whole
    return i64 %result
}

function @main() -> i32 {
  block ^entry:
    %table = addr @table
    %second = index inbounds u8 %table, 20
    %a = call i64 @range(%table)
    %b = call i64 @range(%second)
    %c = call i64 @range(0)
    %ab = binary mul i64 %a, 10000
    %abb = binary add i64 %ab, %b
    %abc = binary mul i64 %abb, 1000
    %all = binary add i64 %abc, %c
    %d = call i64 @given(0, 12884901892)
    %e = call i64 @given(%second, 12884901892)
    %de = binary mul i64 %d, 10000
    %dee = binary add i64 %de, %e
    %every = binary xor i64 %all, %dee
    %wrong = cmp ne i64 %every, 128906629991626
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
