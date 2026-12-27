# A mask keeps the five low bits of a sum. 16128 has none of them, and no carry
# comes down from it, so it is left out, also below another sum.
function @palette_index(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %four = binary shl i64 %a, 2
    %base = binary add i64 %four, 16128
    %place = binary add i64 %base, %b
    %low = binary and i64 %place, 31
    return i64 %low
}

# 15 - x has the low four bits of x turned over.
function @from_the_left(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %left = binary sub i64 15, %x
    %bit = binary and i64 %left, 15
    %r = binary ushr i64 %y, %bit
    return i64 %r
}

# 24 has a bit that the mask keeps, and 7 - x turns over three bits only.
function @kept(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %sum = binary add i64 %x, 24
    %a = binary and i64 %sum, 31
    %left = binary sub i64 7, %y
    %b = binary and i64 %left, 15
    %sixteen = binary shl i64 %b, 8
    %r = binary or i64 %a, %sixteen
    return i64 %r
}

# The sum is read twice, and the same sum is asked for again. Neither may get
# the value without the constant.
function @read_elsewhere(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %sum = binary add i64 %x, 4096
    %place = binary add i64 %sum, %y
    %low = binary and i64 %place, 63
    %again = binary add i64 %x, 4096
    %r = binary mul i64 %again, %low
    return i64 %r
}

function @main() -> i32 {
  block ^entry:
    %p = call i64 @palette_index(255, 6)
    %p_ok = cmp eq i64 %p, 2
    branch %p_ok, ^one, ^bad
  block ^one:
    %f = call i64 @from_the_left(20, 6144)
    %f_ok = cmp eq i64 %f, 3
    branch %f_ok, ^two, ^bad
  block ^two:
    %k = call i64 @kept(9, 9)
    %k_ok = cmp eq i64 %k, 3585
    branch %k_ok, ^three, ^bad
  block ^three:
    %r = call i64 @read_elsewhere(4, 1)
    %r_ok = cmp eq i64 %r, 20500
    branch %r_ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
