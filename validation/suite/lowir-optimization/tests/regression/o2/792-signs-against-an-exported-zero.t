# The mask of the bytes below zero is the mask of the signs. The zero is a
# constant that other modules can name too, and that nobody writes.
global @zero : obj<16x16> [storage=readonly] = {
  zero 16
}
global @replaced : obj<16x16> [storage=readonly, binding=weak, replaceable=yes] = {
  zero 16
}
global @bytes : obj<16x16> = {
  u8 7
  u8 1
  u8 7
  u8 200
  u8 7
  zero 11
}

function @where_seven(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %seven = vector fromi32 117901063
    %sevens = vector pshufd %seven, 0
    %bytes = load v128 %p
    %same = vector pcmpeqb %bytes, %sevens
    %at = addr @zero
    %zero = load v128 %at
    %below = vector pcmpgtb %zero, %same
    %mask = vector pmovmskb %below
    return i32 %mask
}

# Another definition can take the place of this zero.
function @signs(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %bytes = load v128 %p
    %at = addr @replaced
    %zero = load v128 %at
    %below = vector pcmpgtb %zero, %bytes
    %mask = vector pmovmskb %below
    return i32 %mask
}

function @main() -> i32 {
  block ^entry:
    %bytes = addr @bytes
    %seven = call i32 @where_seven(%bytes)
    %signs = call i32 @signs(%bytes)
    %high = binary shl i32 %signs, 8
    %both = binary or i32 %seven, %high
    %wrong = cmp ne i32 %both, 2069
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
