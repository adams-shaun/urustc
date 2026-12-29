# An address has 32 bits here. C++ computes the distance to an element in 64,
# but only the lower half of it reaches the address. In @element the size of
# an element says the factor, in @field a product of 32 bits does.
target wasm32 1

function @element(%numbers : ptr, %at : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %wide = convert zext i64 u32 %at
    %distance = binary mul i64 %wide, 4
    %place = index inbounds i8 %numbers, %distance
    %number = load i32 %place
    return i32 %number
}

function @field(%records : ptr, %at : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %wide = convert sext i64 i32 %at
    %distance = binary mul i64 %wide, 12
    %record = index i8 %records, %distance
    %place = index i8 %record, 8
    %number = load i32 %place
    return i32 %number
}

# The upper half of this product counts, since it is not an address.
function @product(%at : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %wide = convert zext i64 u32 %at
    %distance = binary mul i64 %wide, 12
    return i64 %distance
}
