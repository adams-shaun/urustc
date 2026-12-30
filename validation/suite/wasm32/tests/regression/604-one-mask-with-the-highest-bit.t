target wasm32 1

# Two masks in a row can be one. An `i32.const` holds its number with the sign,
# so where the highest bit is in both masks, the number of the one is negative.
function @half(%x : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %a = binary and i64 %x, 0x80009c2f
    %t = convert trunc u32 i64 %a
    %b = binary and u32 %t, 0xf0009ce2
    return u32 %b
}

function @word(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %a = binary and u32 %x, 0x80009c2f
    %b = binary and u32 %a, 0xf0009ce2
    return u32 %b
}
