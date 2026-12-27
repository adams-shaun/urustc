# A slice is one number here: 32 bits of address, and its length above them. An
# address that is taken out of it again is the one that was put in, and so is a
# number. Neither the mask nor the length has a part in it.
target wasm32 1

function @element(%list : ptr, %count : u32, %k : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %data = load ptr %list
    %wide = copy i64 %data
    %low = binary and i64 %wide, 4294967295
    %length = convert zext i64 u32 %count
    %high = binary shl i64 %length, 32
    %slice = binary or i64 %low, %high
    %again = copy ptr %slice
    %place = index u8 %again, %k
    %byte = load u8 %place
    return u8 %byte
}

# The parts are the other way round, and the address was a number before.
function @number(%at : u32, %count : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %length = convert zext i64 u32 %count
    %high = binary shl i64 %length, 32
    %low = convert zext i64 u32 %at
    %slice = binary or i64 %high, %low
    %data = copy ptr %slice
    %byte = load u8 %data
    return u8 %byte
}

# A control: these upper bits begin at bit 31, so one of them is in the address.
function @overlapping(%data : ptr, %count : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %wide = copy i64 %data
    %low = binary and i64 %wide, 4294967295
    %length = convert zext i64 u32 %count
    %high = binary shl i64 %length, 31
    %slice = binary or i64 %low, %high
    %again = copy ptr %slice
    %byte = load u8 %again
    return u8 %byte
}

# And this mask changes the address.
function @aligned(%data : ptr) -> u8 [no_inline=yes] {
  block ^entry:
    %wide = copy i64 %data
    %low = binary and i64 %wide, 4294967292
    %again = copy ptr %low
    %byte = load u8 %again
    return u8 %byte
}
