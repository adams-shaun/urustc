# A tag has a niche: 250 and 251 stand for the variants 0 and 1, and all other
# values belong to variant 2, whose data they are. The index of the variant is
# chosen with a mask: `tag - 250` where that is below 2, and otherwise 2. A
# test of the index is a test of the tag, in one comparison with a constant.
function @is_first(%word : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %tag = convert trunc u32 i64 %word
    %at = binary sub u32 %tag, 250
    %niche = cmp ult u32 %at, 2
    %one = convert trunc u32 i64 %niche
    %mask = binary sub u32 0, %one
    %flipped = binary xor u32 %at, 2
    %kept = binary and u32 %flipped, %mask
    %index = binary xor u32 %kept, 2
    %is = cmp eq u32 %index, 0
    return i64 %is
}

function @is_data(%word : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %tag = convert trunc u32 i64 %word
    %at = binary sub u32 %tag, 250
    %niche = cmp ult u32 %at, 2
    %one = convert trunc u32 i64 %niche
    %mask = binary sub u32 0, %one
    %flipped = binary xor u32 %at, 2
    %kept = binary and u32 %flipped, %mask
    %index = binary xor u32 %kept, 2
    %is = cmp eq u32 %index, 2
    return i64 %is
}

# No tag has index 3.
function @is_fourth(%word : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %tag = convert trunc u32 i64 %word
    %at = binary sub u32 %tag, 250
    %niche = cmp ult u32 %at, 2
    %one = convert trunc u32 i64 %niche
    %mask = binary sub u32 0, %one
    %flipped = binary xor u32 %at, 2
    %kept = binary and u32 %flipped, %mask
    %index = binary xor u32 %kept, 2
    %is = cmp eq u32 %index, 3
    return i64 %is
}

# A control: the values of the tag that pass are 250 and the odd one 7, which
# no single comparison finds.
function @two_places(%word : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %tag = convert trunc u32 i64 %word
    %at = binary sub u32 %tag, 250
    %seven = cmp eq u32 %tag, 7
    %one = convert trunc u32 i64 %seven
    %mask = binary sub u32 %one, 1
    %kept = binary and u32 %at, %mask
    %is = cmp eq u32 %kept, 0
    return i64 %is
}

function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^round

  block ^round:
    %tag = phi i64 [^entry: 0, ^round: %next]
    %sum = phi i64 [^entry: 0, ^round: %total]
    %a = call i64 @is_first(%tag)
    %b = call i64 @is_data(%tag)
    %c = call i64 @is_fourth(%tag)
    %d = call i64 @two_places(%tag)
    %b8 = binary mul i64 %b, 8
    %c4 = binary mul i64 %c, 4096
    %d6 = binary mul i64 %d, 65536
    %ab = binary add i64 %a, %b8
    %cd = binary add i64 %c4, %d6
    %all = binary add i64 %ab, %cd
    %total = binary add i64 %sum, %all
    %next = binary add i64 %tag, 1
    %more = cmp ult i64 %next, 256
    branch %more, ^round, ^done

  block ^done:
    %wrong = cmp ne i64 %total, 133105
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
