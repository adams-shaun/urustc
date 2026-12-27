# `crc32` reads 32 bits of the register it adds to. The state is a u32, so the
# block may not rely on the upper half of the register, and nothing else reads
# it: the state needs no instruction between two steps. The other block reads
# all 64 bits of its operand, so the state is extended for it.
assembly @crc32 intel none 1 24 7 3 {
  operand u32 0 1 3 0 0 {
    alternative 1 0 -1 {
      group (rax:0)
    }
  }
  operand i64 2 -1 1 0 0 {
    alternative 1 0 -1 {
      group (rsi:0)
    }
  }
  text "crc32 rax, rsi"
}
assembly @xorshift intel none 1 24 7 3 {
  operand i64 0 1 3 0 0 {
    alternative 1 0 -1 {
      group (rax:0)
    }
  }
  operand i64 2 -1 1 0 0 {
    alternative 1 0 -1 {
      group (rsi:0)
    }
  }
  text "rol rax, 7; xor rax, rsi"
}

function @sum(%words : ptr, %end : ptr) -> u32 [no_inline=yes] {
  slot $place : u32
  block ^entry:
    jump ^step

  block ^step:
    %at = phi ptr [^entry: %words, ^step: %next]
    %state = phi u32 [^entry: 4294967295, ^step: %after]
    %word = load i64 %at
    %next = index inbounds i8 %at, 8
    %place = addr $place
    asm @crc32(%state, %place, %word)
    %after = load u32 $place
    %last = cmp eq ptr %next, %end
    branch %last, ^done, ^step

  block ^done:
    %result = unary bitnot u32 %after
    return u32 %result
}

function @mix(%words : ptr, %end : ptr) -> u32 [no_inline=yes] {
  slot $place : i64
  block ^entry:
    jump ^step

  block ^step:
    %at = phi ptr [^entry: %words, ^step: %next]
    %state = phi u32 [^entry: 4294967295, ^step: %after]
    %word = load i64 %at
    %next = index inbounds i8 %at, 8
    %place = addr $place
    %wide = convert zext i64 u32 %state
    asm @xorshift(%wide, %place, %word)
    %whole = load i64 $place
    %after = convert trunc u32 i64 %whole
    %last = cmp eq ptr %next, %end
    branch %last, ^done, ^step

  block ^done:
    return u32 %after
}

function @main() -> i64 {
  slot $words : obj<32x8>
  block ^entry:
    %words = addr $words
    %second = index inbounds i8 %words, 8
    %third = index inbounds i8 %words, 16
    %fourth = index inbounds i8 %words, 24
    %end = index inbounds i8 %words, 32
    store i64 -1147797409030816545, %words
    store i64 1311768467463790320, %second
    store i64 -1, %third
    store i64 81985529216486895, %fourth
    %sum = call u32 @sum(%words, %end)
    %mix = call u32 @mix(%words, %end)
    %a = cmp ne u32 %sum, 2742215535
    %b = cmp ne u32 %mix, 705180271
    %wrong = binary or i64 %a, %b
    return i64 %wrong
}
