global @tokens : obj<64x8> [binding=internal] = {
  i64 3
  u32 1025
  u32 9
  i64 4
  u32 1538
  u32 9
  i64 5
  u32 2051
  u32 9
  i64 77
  u32 11
  u32 9
}

# Twelve bytes in one i128: a number, a tag and three more bytes of a token.
# The tag 11 stands for no token, and the number is then an error.
function @next(%cursor : ptr) -> i128 [no_inline=yes] {
  block ^entry:
    %at = load i64 %cursor
    %after = binary add i64 %at, 1
    store i64 %after, %cursor
    %tokens = addr @tokens
    %offset = binary mul i64 %at, 16
    %token = index i8 %tokens, %offset
    %number = load i64 %token
    %place = index i8 %token, 8
    %tag = load u32 %place
    %low = convert zext i128 i64 %number
    %wide = convert zext i128 u32 %tag
    %high = binary shl i128 %wide, 64
    %both = binary or i128 %low, %high
    return i128 %both
}

# Copies all twelve bytes of a token, and of an error only its number: the
# three bytes beside the tag are of no interest then.
function @branch(%result : i128) -> i128 [binding=internal, inline_hint=yes] {
  slot $from : obj<16x4>
  slot $to : obj<16x4>
  block ^entry:
    store i128 %result, $from
    %from = addr $from
    %place = index inbounds u8 %from, 8
    %tag = load u8 %place
    %some = cmp ne u8 %tag, 11
    branch %some, ^token, ^error
  block ^error:
    %to = addr $to
    %mark = index inbounds u8 %to, 8
    store u8 11, %mark
    copyobj 8x4 $from, $to
    jump ^join
  block ^token:
    copyobj 12x4 $from, $to
    jump ^join
  block ^join:
    %out = addr $to
    %number = load i64 %out
    %rest = index inbounds u8 %out, 8
    %bytes = load u32 %rest
    %wide = convert zext i64 u32 %bytes
    %low = convert zext i128 i64 %number
    %over = convert zext i128 i64 %wide
    %high = binary shl i128 %over, 64
    %both = binary or i128 %low, %high
    return i128 %both
}

# Adds up number times kind until the error, and that at last.
function @sum(%cursor : ptr) -> i64 [no_inline=yes] {
  slot $flow : obj<16x4>
  slot $token : obj<16x4>
  slot $sum : i64
  block ^entry:
    store i64 0, $sum
    jump ^loop
  block ^loop:
    %result = call i128 @next(%cursor)
    %flow = call i128 @branch(%result)
    store i128 %flow, $flow
    %flows = addr $flow
    %place = index inbounds u8 %flows, 8
    %tag = load u8 %place
    %some = cmp ne u8 %tag, 11
    branch %some, ^token, ^error
  block ^token:
    copyobj 12x4 $flow, $token
    %token = addr $token
    %number = load i64 %token
    %kinds = index inbounds u8 %token, 9
    %kind = load u8 %kinds
    %wide = convert zext i64 u8 %kind
    %product = binary mul i64 %number, %wide
    %sum = load i64 $sum
    %more = binary add i64 %sum, %product
    store i64 %more, $sum
    jump ^loop
  block ^error:
    %code = load i64 $flow
    %total = load i64 $sum
    %all = binary add i64 %total, %code
    return i64 %all
}

# The other way round: a copy of twelve bytes, or a constant, is read as one
# `i128`.
function @token(%index : i64, %known : i1) -> i128 [no_inline=yes] {
  slot $token : obj<16x4>
  block ^entry:
    branch %known, ^copy, ^none
  block ^copy:
    %tokens = addr @tokens
    %offset = binary mul i64 %index, 16
    %from = index i8 %tokens, %offset
    copyobj 12x4 %from, $token
    jump ^join
  block ^none:
    store i128 202914184810805067783, $token
    jump ^join
  block ^join:
    %both = load i128 $token
    return i128 %both
}

# 3*4 + 4*6 + 5*8 + 77 = 153, 5 + 2051, and 7 + 11
function @main() -> i32 {
  slot $cursor : i64
  block ^entry:
    store i64 0, $cursor
    %cursor = addr $cursor
    %sum = call i64 @sum(%cursor)
    %wrong = cmp ne i64 %sum, 153
    branch %wrong, ^bad, ^tokens
  block ^tokens:
    %third = call i128 @token(2, 1)
    %number = convert trunc i64 i128 %third
    %over = binary ushr i128 %third, 64
    %rest = convert trunc u32 i128 %over
    %wide = convert zext i64 u32 %rest
    %one = binary add i64 %number, %wide
    %wrong2 = cmp ne i64 %one, 2056
    branch %wrong2, ^bad, ^nothing
  block ^nothing:
    %none = call i128 @token(2, 0)
    %number2 = convert trunc i64 i128 %none
    %over2 = binary ushr i128 %none, 64
    %rest2 = convert trunc u32 i128 %over2
    %wide2 = convert zext i64 u32 %rest2
    %two = binary add i64 %number2, %wide2
    %wrong3 = cmp ne i64 %two, 18
    branch %wrong3, ^bad, ^good
  block ^bad:
    return i32 1
  block ^good:
    return i32 0
}
