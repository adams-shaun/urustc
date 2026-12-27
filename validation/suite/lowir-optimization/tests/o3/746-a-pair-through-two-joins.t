# The state of a walk is two numbers in one word. A round either changes both
# or leaves the word as it is, so the word goes from the join of the loop to
# the join of the two ways and back. Only its halves are ever read. Each of the
# joins can be split if the other is, and not without it.
function @walk(%start : u32, %rounds : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %low = convert zext i64 u32 %start
    %pair = binary or i64 %low, 4294967296
    jump ^round

  block ^round:
    %now = phi i64 [^entry: %pair, ^next: %then]
    %n = phi u32 [^entry: 0, ^next: %up]
    %place = convert trunc u32 i64 %now
    %odd = binary and u32 %place, 1
    branch %odd, ^change, ^next

  block ^change:
    %step_part = binary ushr i64 %now, 32
    %step = convert trunc u32 i64 %step_part
    %moved = binary add u32 %place, %step
    %longer = binary add u32 %step, 2
    %new_low = convert zext i64 u32 %moved
    %new_high = convert zext i64 u32 %longer
    %new_up = binary shl i64 %new_high, 32
    %new = binary or i64 %new_low, %new_up
    jump ^next

  block ^next:
    %then = phi i64 [^round: %now, ^change: %new]
    %up = binary add u32 %n, 1
    %again = cmp ult u32 %up, %rounds
    branch %again, ^round, ^done

  block ^done:
    %end = convert trunc u32 i64 %then
    %last_part = binary ushr i64 %then, 32
    %last = convert trunc u32 i64 %last_part
    %result = binary xor u32 %end, %last
    return u32 %result
}

# A control: the word itself is stored on the way.
function @walk_and_tell(%start : u32, %rounds : u32, %to : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %low = convert zext i64 u32 %start
    %pair = binary or i64 %low, 4294967296
    jump ^round

  block ^round:
    %now = phi i64 [^entry: %pair, ^next: %then]
    %n = phi u32 [^entry: 0, ^next: %up]
    %place = convert trunc u32 i64 %now
    %odd = binary and u32 %place, 1
    branch %odd, ^change, ^next

  block ^change:
    %step_part = binary ushr i64 %now, 32
    %step = convert trunc u32 i64 %step_part
    %moved = binary add u32 %place, %step
    %longer = binary add u32 %step, 2
    %new_low = convert zext i64 u32 %moved
    %new_high = convert zext i64 u32 %longer
    %new_up = binary shl i64 %new_high, 32
    %new = binary or i64 %new_low, %new_up
    jump ^next

  block ^next:
    %then = phi i64 [^round: %now, ^change: %new]
    store i64 %then, %to
    %up = binary add u32 %n, 1
    %again = cmp ult u32 %up, %rounds
    branch %again, ^round, ^done

  block ^done:
    %end = convert trunc u32 i64 %then
    return u32 %end
}

function @main() -> i32 [role=entry] {
  slot $told : i64
  block ^entry:
    %one = call u32 @walk(7, 5)
    %a = cmp ne u32 %one, 11
    %two = call u32 @walk(6, 5)
    %b = cmp ne u32 %two, 7
    %to = addr $told
    %three = call u32 @walk_and_tell(7, 5, %to)
    %c = cmp ne u32 %three, 8
    %word = load i64 %to
    %d = cmp ne i64 %word, 12884901896
    %ab = binary or i64 %a, %b
    %abc = binary or i64 %ab, %c
    %wrong = binary or i64 %abc, %d
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
