# Rust short-circuit comparisons use the word as the condition and
# its low bit as one arm. Both uses denote the same boolean.
function @inside(%x : u8) -> i1 [no_inline=yes] {
  block ^entry:
    %a = cmp uge u8 %x, 1
    %b = cmp ule u8 %x, 9
    %ca = convert trunc i1 i64 %a
    %cb = convert trunc i1 i64 %b
    %v = select i1 %a, %cb, %ca
    return i1 %v
}

function @outside(%x : u8) -> i1 [no_inline=yes] {
  block ^entry:
    %a = cmp ult u8 %x, 10
    %b = cmp ugt u8 %x, 12
    %ca = convert trunc i1 i64 %a
    %cb = convert trunc i1 i64 %b
    %v = select i1 %a, %ca, %cb
    return i1 %v
}

# A nonzero word can have its low bit clear.
function @arbitrary(%word : i64) -> i1 [no_inline=yes] {
  block ^entry:
    %low = convert trunc i1 i64 %word
    %v = select i1 %word, %low, 1
    return i1 %v
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %even = call i1 @arbitrary(2)
    branch %even, ^fail, ^loop
  block ^loop:
    %i = phi i32 [^entry: 0, ^step: %next]
    %x = convert trunc u8 i32 %i
    %in = call i1 @inside(%x)
    %out = call i1 @outside(%x)
    %lo = binary sub i32 %i, 1
    %hi = binary sub i32 %i, 10
    %a = cmp ult i32 %lo, 9
    %b = cmp uge i32 %hi, 3
    %c = convert trunc i1 i64 %a
    %d = convert trunc i1 i64 %b
    %one = cmp eq i1 %in, %c
    %two = cmp eq i1 %out, %d
    %both = binary and i64 %one, %two
    branch %both, ^step, ^fail
  block ^step:
    %next = binary add i32 %i, 1
    %more = cmp ult i32 %next, 256
    branch %more, ^loop, ^pass
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
