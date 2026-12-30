# A program stores known numbers in an array, one lane at a time, and loads the
# array as a vector. The lanes have one, two, four or eight bytes.

# Eight equal lanes of 16 bits.
function @from_all(%words : ptr) -> i64 [no_inline=yes] {
  slot $lanes : obj<16x2>

  block ^entry:
    %l0 = addr $lanes
    %l1 = index u16 %l0, 1
    %l2 = index u16 %l0, 2
    %l3 = index u16 %l0, 3
    %l4 = index u16 %l0, 4
    %l5 = index u16 %l0, 5
    %l6 = index u16 %l0, 6
    %l7 = index u16 %l0, 7
    store u16 255, %l0
    store u16 255, %l1
    store u16 255, %l2
    store u16 255, %l3
    store u16 255, %l4
    store u16 255, %l5
    store u16 255, %l6
    store u16 255, %l7
    %all = load v128 %l0
    %values = load v128 %words
    %left = vector psubw %all, %values
    %swapped = vector pshufd %left, 78
    %sums = vector paddw %left, %swapped
    %sum = vector toi64 %sums
    return i64 %sum
}

# Lanes of four sizes, stored in no order. Negative numbers fill their own lane
# and no other.
function @sizes(%words : ptr) -> i64 [no_inline=yes] {
  slot $lanes : obj<16x16>

  block ^entry:
    %l0 = addr $lanes
    %l1 = index i8 %l0, 1
    %l2 = index i8 %l0, 2
    %l4 = index i8 %l0, 4
    %l8 = index i8 %l0, 8
    store i16 -2, %l2
    store i64 -3, %l8
    store i8 -1, %l0
    store u32 7, %l4
    store u8 5, %l1
    %all = load v128 %l0
    %values = load v128 %words
    %mixed = vector pxor %all, %values
    %swapped = vector pshufd %mixed, 78
    %sums = vector paddq %mixed, %swapped
    %sum = vector toi64 %sums
    return i64 %sum
}

# One lane is not known.
function @one_open(%n : u16) -> i64 [no_inline=yes] {
  slot $lanes : obj<16x2>

  block ^entry:
    %l0 = addr $lanes
    %l1 = index u16 %l0, 1
    %l2 = index u32 %l0, 1
    %l4 = index i64 %l0, 1
    store u16 1, %l0
    store u16 %n, %l1
    store u32 2, %l2
    store i64 3, %l4
    %all = load v128 %l0
    %swapped = vector pshufd %all, 78
    %sums = vector paddq %all, %swapped
    %sum = vector toi64 %sums
    return i64 %sum
}

# A byte in the middle of a lane is written again.
function @byte_again(%n : u8) -> i64 [no_inline=yes] {
  slot $lanes : obj<16x2>

  block ^entry:
    %l0 = addr $lanes
    %l1 = index u8 %l0, 5
    %l2 = index u32 %l0, 1
    %l4 = index i64 %l0, 1
    store u32 1, %l0
    store u32 2, %l2
    store i64 3, %l4
    store u8 %n, %l1
    %all = load v128 %l0
    %swapped = vector pshufd %all, 78
    %sums = vector paddq %all, %swapped
    %sum = vector toi64 %sums
    return i64 %sum
}

global @words : obj<16x16> [binding=internal] = {
  i16 1
  i16 2
  i16 3
  i16 4
  i16 5
  i16 6
  i16 7
  i16 8
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %words = addr @words
    %from_all = call i64 @from_all(%words)
    %sizes = call i64 @sizes(%words)
    %one_open = call i64 @one_open(9)
    %byte_again = call i64 @byte_again(4)
    %a0 = cmp eq i64 %from_all, 140176685918454264
    %a1 = cmp eq i64 %sizes, -1125908497431050
    %a2 = cmp eq i64 %one_open, 8590524420
    %a3 = cmp eq i64 %byte_again, 4406636445700
    %b0 = binary and i1 %a0, %a1
    %b1 = binary and i1 %a2, %a3
    %good = binary and i1 %b0, %b1
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
