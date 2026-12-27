# Four numbers of 16 bits are read as one word. Every one of them is used by
# itself, and none of the uses needs the whole word: read each from its own
# place, which takes no shift.
global @a : obj<32x16> = {
  u16 257
  u16 4356
  u16 8455
  u16 12554
  u16 16653
  u16 20752
  u16 24851
  u16 28950
  u16 33049
  u16 37148
  u16 41247
  u16 45346
  u16 49445
  u16 53544
  u16 57643
  u16 61742
}
global @b : obj<32x16> = {
  u16 5
  u16 42
  u16 153
  u16 338
  u16 597
  u16 930
  u16 1337
  u16 1818
  u16 2373
  u16 3002
  u16 3705
  u16 4482
  u16 5333
  u16 6258
  u16 7257
  u16 8330
}
global @to : obj<64x16> = {
  zero 64
}

function @apart(%a : ptr, %to : ptr) -> void [no_inline=yes] {
  block ^entry:
    %word = load i64 %a
    %t1 = convert trunc u16 i64 %word
    %t2 = convert zext i32 u16 %t1
    %t3 = binary mul i32 %t2, 3
    %t4 = index i32 %to, 1
    store i32 %t3, %t4
    %t5 = binary ushr i64 %word, 16
    %t6 = convert trunc u16 i64 %t5
    %t7 = convert zext i32 u16 %t6
    %t8 = binary mul i32 %t7, 5
    %t9 = index i32 %to, 6
    store i32 %t8, %t9
    %t10 = binary ushr i64 %word, 32
    %t11 = convert trunc u16 i64 %t10
    %t12 = convert zext i32 u16 %t11
    %t13 = binary mul i32 %t12, 7
    %t14 = index i32 %to, 3
    store i32 %t13, %t14
    %t15 = binary ushr i64 %word, 48
    %t16 = convert trunc u16 i64 %t15
    %t17 = convert zext i32 u16 %t16
    %t18 = binary mul i32 %t17, 9
    %t19 = index i32 %to, 4
    store i32 %t18, %t19
    return void
}

# The word is used as a whole as well, so it is loaded anyway.
function @whole(%a : ptr, %to : ptr) -> void [no_inline=yes] {
  block ^entry:
    %word = load i64 %a
    %t1 = index i64 %to, 4
    store i64 %word, %t1
    %t2 = binary ushr i64 %word, 16
    %t3 = convert trunc u16 i64 %t2
    %t4 = convert zext i32 u16 %t3
    %t5 = binary mul i32 %t4, 11
    store i32 %t5, %to
    %t6 = binary ushr i64 %word, 48
    %t7 = convert trunc u16 i64 %t6
    %t8 = convert zext i32 u16 %t7
    %t9 = binary mul i32 %t8, 11
    %t10 = index i32 %to, 2
    store i32 %t9, %t10
    return void
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = addr @a
    %b = addr @b
    %to = addr @to
    call void @apart(%a, %to)
    call void @whole(%b, %to)
    jump ^round

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %sum = phi u32 [^entry: 7, ^round: %next]
    %place = index u8 %to, %at
    %byte = load u8 %place
    %wide = convert zext u32 u8 %byte
    %times = binary mul u32 %sum, 31
    %next = binary add u32 %times, %wide
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, 64
    branch %again, ^round, ^done

  block ^done:
    %high = binary ushr u32 %next, 11
    %both = binary xor u32 %next, %high
    %low = binary and u32 %both, 127
    return i32 %low
}
