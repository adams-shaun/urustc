# An address has 32 bits here, and so has the counter. It needs no wider copy,
# but %place1 to %place3 are still steps from %place0. Without that, the four
# numbers of a round do not look like neighbours, and no vector takes them.
target wasm32 1

function @mixed(%numbers : ptr, %seed : u32) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^round
  block ^round:
    %at = phi u32 [^entry: 0, ^round: %next]
    %sum = phi u32 [^entry: 0, ^round: %sum3]
    %place0 = index inbounds u32 %numbers, %at
    %number0 = load u32 %place0
    %product0 = binary mul u32 %number0, 3
    %seeded0 = binary add u32 %product0, %seed
    %high0 = binary ushr u32 %number0, 5
    %low0 = binary add u32 %high0, 11
    %mixed0 = binary xor u32 %seeded0, %low0
    %sum0 = binary add u32 %sum, %mixed0
    %at1 = binary add nowrap u32 %at, 1
    %place1 = index inbounds u32 %numbers, %at1
    %number1 = load u32 %place1
    %product1 = binary mul u32 %number1, 3
    %seeded1 = binary add u32 %product1, %seed
    %high1 = binary ushr u32 %number1, 5
    %low1 = binary add u32 %high1, 17
    %mixed1 = binary xor u32 %seeded1, %low1
    %sum1 = binary add u32 %sum0, %mixed1
    %at2 = binary add nowrap u32 %at, 2
    %place2 = index inbounds u32 %numbers, %at2
    %number2 = load u32 %place2
    %product2 = binary mul u32 %number2, 3
    %seeded2 = binary add u32 %product2, %seed
    %high2 = binary ushr u32 %number2, 5
    %low2 = binary add u32 %high2, 23
    %mixed2 = binary xor u32 %seeded2, %low2
    %sum2 = binary add u32 %sum1, %mixed2
    %at3 = binary add nowrap u32 %at, 3
    %place3 = index inbounds u32 %numbers, %at3
    %number3 = load u32 %place3
    %product3 = binary mul u32 %number3, 3
    %seeded3 = binary add u32 %product3, %seed
    %high3 = binary ushr u32 %number3, 5
    %low3 = binary add u32 %high3, 29
    %mixed3 = binary xor u32 %seeded3, %low3
    %sum3 = binary add u32 %sum2, %mixed3
    %next = binary add nowrap u32 %at, 4
    %more = cmp ult u32 %next, 2048
    branch %more, ^round, ^done
  block ^done:
    return u32 %sum3
}
