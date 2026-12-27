# The first bytes behind a `readonly` parameter stay the same while the function
# runs, whatever it stores and calls. A load of them is needed only once.
global @table : obj<32x8> = {
  i64 3
  i64 5
  i64 9
  i64 1
}
global @seen : obj<8x8> = {
  zero 8
}

# It could write anything.
function @note(%to : ptr) -> void [no_inline=yes] {
  block ^entry:
    %old = load i64 @seen
    %new = binary add i64 %old, 1
    store i64 %new, @seen
    %count = load i64 %to
    %up = binary add i64 %count, 1
    store i64 %up, %to
    return void
}

# Neither the store nor the call changes the second element.
function @twice(%table : ptr [alias=readonly, object_bytes=24], %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %place = index i64 %table, 1
    %before = load i64 %place
    store i64 %before, %to
    call void @note(%to)
    %after = load i64 %place
    %both = binary mul i64 %before, %after
    return i64 %both
}

# All of the loads can be made in front of the loop. The second and the third one
# are behind a test, but the bytes are there to be read.
function @walk(%table : ptr [alias=readonly, object_bytes=24], %rounds : i64, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %k = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 0, ^next: %more]
    %empty = load i64 %table
    %none = cmp eq i64 %empty, %k
    branch %none, ^next, ^look

  block ^look:
    %first = index i64 %table, 1
    %second = index i64 %table, 2
    %a = load i64 %first
    %b = load i64 %second
    %x = binary mul i64 %a, %k
    %y = binary xor i64 %x, %b
    jump ^next

  block ^next:
    %z = phi i64 [^round: 0, ^look: %y]
    call void @note(%to)
    %more = binary add i64 %sum, %z
    %up = binary add i64 %k, 1
    %again = cmp ult i64 %up, %rounds
    branch %again, ^round, ^done

  block ^done:
    return i64 %more
}

# The fourth element is not among these bytes, and the call changes it.
function @further_on(%table : ptr [alias=readonly, object_bytes=24]) -> i64 [no_inline=yes] {
  block ^entry:
    %place = index i64 %table, 3
    %before = load i64 %place
    call void @note(%place)
    %after = load i64 %place
    %tens = binary mul i64 %after, 10
    %both = binary add i64 %before, %tens
    return i64 %both
}

function @main() -> i32 [role=entry] {
  slot $to : obj<8x8>

  block ^entry:
    %to = addr $to
    %table = addr @table
    %a = call i64 @twice(%table, %to)
    %b = call i64 @walk(%table, 5, %to)
    %c = call i64 @further_on(%table)
    %d = load i64 %to
    %e = load i64 @seen
    %ab = binary add i64 %a, %b
    %abc = binary xor i64 %ab, %c
    %de = binary mul i64 %d, %e
    %all = binary add i64 %abc, %de
    %low = convert trunc i32 i64 %all
    %status = binary and i32 %low, 127
    return i32 %status
}
