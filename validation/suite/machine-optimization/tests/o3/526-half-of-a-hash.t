# The low half of a hash is a mask of 32 one bits. The hash itself is used
# later, so the half goes to another register: one 32-bit move does that and
# clears the rest, and no `and` has to follow it.
global @table : obj<64x8> = {
  i64 1
  i64 2
  i64 3
  i64 4
  i64 5
  i64 6
  i64 7
  i64 8
}

function @look_up(%word : i64, %table : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %product = binary mul i64 %word, 1099511628211
    %half = binary ushr i64 %product, 32
    %hash = binary xor i64 %product, %half
    %low = binary and i64 %hash, 4294967295
    %scaled = binary mul i64 %low, 8
    %place = binary ushr i64 %scaled, 32
    %at = index i64 %table, %place
    %value = load i64 %at
    %result = binary add i64 %value, %hash
    return i64 %result
}

# A control: 33 bits are no register.
function @one_more(%word : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %low = binary and i64 %word, 8589934591
    %both = binary mul i64 %low, %word
    return i64 %both
}

function @main() -> i64 {
  block ^entry:
    %table = addr @table
    %a = call i64 @look_up(3, %table)
    %b = call i64 @one_more(12884901891)
    %wa = cmp ne i64 %a, 3298534884890
    %wb = cmp ne i64 %b, 51539607561
    %wrong = binary or i64 %wa, %wb
    return i64 %wrong
}
