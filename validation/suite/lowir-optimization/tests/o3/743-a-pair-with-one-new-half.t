# A slice iterator returned in one word: the place in the low half, the end in
# the high half. Each round takes the word apart, moves the place and puts the
# end back as it was. Nothing else reads the word, so its halves can go round
# on their own, and the end no longer changes at all.
global @cells : obj<64x4> = {
  u32 1
  u32 2
  u32 3
  u32 4
  u32 5
  u32 6
  u32 7
  u32 8
  zero 32
}

function @sum(%from : u32, %to : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %low = convert zext i64 u32 %from
    %high = convert zext i64 u32 %to
    %up = binary shl i64 %high, 32
    %pair = binary or i64 %low, %up
    jump ^round

  block ^round:
    %now = phi i64 [^entry: %pair, ^step: %next]
    %total = phi u32 [^entry: 0, ^step: %more]
    %place = convert trunc u32 i64 %now
    %end_part = binary ushr i64 %now, 32
    %end = convert trunc u32 i64 %end_part
    %last = cmp eq u32 %place, %end
    branch %last, ^done, ^step

  block ^step:
    %wide = convert zext i64 u32 %place
    %base = addr @cells
    %cell = index u32 %base, %wide
    %value = load u32 %cell
    %product = binary mul u32 %total, 3
    %more = binary add u32 %product, %value
    %moved = binary add u32 %place, 1
    %kept = binary and i64 %now, -4294967296
    %new = convert zext i64 u32 %moved
    %next = binary or i64 %kept, %new
    jump ^round

  block ^done:
    return u32 %total
}

# A control: the new word is also the result.
function @pair_after(%from : u32, %to : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %low = convert zext i64 u32 %from
    %high = convert zext i64 u32 %to
    %up = binary shl i64 %high, 32
    %pair = binary or i64 %low, %up
    jump ^round

  block ^round:
    %now = phi i64 [^entry: %pair, ^round: %next]
    %place = convert trunc u32 i64 %now
    %base = addr @cells
    %wide = convert zext i64 u32 %place
    %cell = index u32 %base, %wide
    %value = load u32 %cell
    %moved = binary add u32 %place, %value
    %kept = binary and i64 %now, -4294967296
    %new = convert zext i64 u32 %moved
    %next = binary or i64 %kept, %new
    %again = cmp ult u32 %moved, 7
    branch %again, ^round, ^done

  block ^done:
    return i64 %next
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %sum = call u32 @sum(2, 7)
    %a = cmp ne u32 %sum, 421
    %after = call i64 @pair_after(1, 9)
    %b = cmp ne i64 %after, 38654705671
    %wrong = binary or i64 %a, %b
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
