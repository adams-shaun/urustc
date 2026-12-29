# In both functions two inputs change places, which takes a third register for
# the time between, and another input belongs in r10. Whichever register the
# moves pass through, no input may lose its value to them.
assembly @weigh intel none 1 0 0 5 {
  operand i64 -1 0 2 0 0 { alternative 1 0 -1 { group (rax:0) } }
  operand i64 1 -1 1 0 0 { alternative 1 0 -1 { group (rsi:0) } }
  operand i64 2 -1 1 0 0 { alternative 1 0 -1 { group (rdi:0) } }
  operand i64 3 -1 1 0 0 { alternative 1 0 -1 { group (r11:0) } }
  operand i64 4 -1 1 0 0 { alternative 1 0 -1 { group (r10:0) } }
  text "lea rax, [rdi + 2*rsi]; lea rax, [rax + 4*r10]; lea rax, [rax + 8*r11]"
}
assembly @twice intel none 1 0 0 4 {
  operand i64 -1 0 2 0 0 { alternative 1 0 -1 { group (rax:0) } }
  operand i64 1 -1 1 0 0 { alternative 1 0 -1 { group (rsi:0) } }
  operand i64 2 -1 1 0 0 { alternative 1 0 -1 { group (rdi:0) } }
  operand i64 3 -1 1 0 0 { alternative 1 0 -1 { group (r10:0) } }
  text "lea rax, [rdi + 2*rsi]; lea rax, [rax + 4*r10]"
}
function @weighted(%a : i64, %b : i64, %c : i64, %d : i64, %sum : ptr) -> void [no_inline=yes] {
  block ^entry:
    asm @weigh(%sum, %a, %b, %c, %d)
    return void
}
function @one_twice(%a : i64, %b : i64, %sum : ptr) -> void [no_inline=yes] {
  block ^entry:
    asm @twice(%sum, %a, %b, %a)
    return void
}
function @main() -> i64 {
  slot $sum : i64
  block ^entry:
    %place = addr $sum
    call void @weighted(1, 10, 100, 1000, %place)
    %first = load i64 %place
    call void @one_twice(1, 10, %place)
    %second = load i64 %place
    %one = binary sub i64 %first, 4812
    %two = binary sub i64 %second, 16
    %all = binary or i64 %one, %two
    return i64 %all
}
