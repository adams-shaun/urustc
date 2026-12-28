# Two counters of a loop move by the same amount, so what one of them is follows
# from the other one. If a counter is only compared with an end, the other one
# can tell the end as well.
target wasi 1

# `%left` counts down from `%size - %from` while `%at` counts up from `%from`.
# Together they are always `%size`.
function @fill(%to : ptr, %from : i32, %size : i32, %most : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %room = binary sub i32 %size, %from
    jump ^loop
  block ^loop:
    %more = phi i32 [^entry: %most, ^next: %more1]
    %left = phi i32 [^entry: %room, ^next: %left1]
    %at = phi i32 [^entry: %from, ^next: %at1]
    %some = cmp gt i32 %more, 0
    branch %some, ^next, ^done
  block ^next:
    %place = index i8 %to, %at
    store volatile u8 7, %place
    %at1 = binary add i32 %at, 1
    %left1 = binary sub i32 %left, 1
    %more1 = binary sub i32 %more, 1
    %full = cmp eq i32 %left1, 0
    branch %full, ^done, ^loop
  block ^done:
    return i32 0
}

# Both count up, one of them from zero. The end of `%at` is `%from + %count`.
function @along(%to : ptr, %from : u32, %count : u32) -> i32 [no_inline=yes] {
  block ^entry:
    branch %count, ^loop, ^done
  block ^loop:
    %i = phi u32 [^entry: 0, ^next: %i1]
    %at = phi u32 [^entry: %from, ^next: %at1]
    %place = index i8 %to, %at
    %byte = load volatile u8 %place
    %some = cmp ne u8 %byte, 0
    branch %some, ^next, ^done
  block ^next:
    %at1 = binary add u32 %at, 1
    %i1 = binary add u32 %i, 1
    %again = cmp ne u32 %i1, %count
    branch %again, ^loop, ^done
  block ^done:
    return i32 0
}

# The number of passes left is asked for by the branch itself, and the passes go
# down to `%rest` in the second loop.
function @passes(%to : ptr, %from : u32, %count : u32, %rest : u32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %left = phi u32 [^entry: %count, ^next: %left1]
    %at = phi u32 [^entry: %from, ^next: %at1]
    %place = index i8 %to, %at
    %byte = load volatile u8 %place
    %some = cmp ne u8 %byte, 0
    branch %some, ^next, ^done
  block ^next:
    %at1 = binary add u32 %at, 1
    %left1 = binary sub u32 %left, 1
    branch %left1, ^loop, ^done
  block ^done:
    return i32 0
}
function @down_to(%to : ptr, %from : u32, %count : u32, %rest : u32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %left = phi u32 [^entry: %count, ^next: %left1]
    %at = phi u32 [^entry: %from, ^next: %at1]
    %place = index i8 %to, %at
    %byte = load volatile u8 %place
    %some = cmp ne u8 %byte, 0
    branch %some, ^next, ^done
  block ^next:
    %at1 = binary add u32 %at, 4
    %left1 = binary sub u32 %left, 4
    %again = cmp ne u32 %left1, %rest
    branch %again, ^loop, ^done
  block ^done:
    return i32 0
}

# Something reads the second counter, so it has to be there anyway.
function @both_read(%to : ptr, %from : u32, %count : u32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %left = phi u32 [^entry: %count, ^next: %left1]
    %at = phi u32 [^entry: %from, ^next: %at1]
    %place = index i32 %to, %at
    %word = load volatile u32 %place
    %some = cmp ne u32 %word, %left
    branch %some, ^next, ^done
  block ^next:
    %at1 = binary add u32 %at, 1
    %left1 = binary sub u32 %left, 1
    branch %left1, ^loop, ^done
  block ^done:
    return i32 0
}

# The counters are not in step. No fixed sum or difference tells the end.
function @faster(%to : ptr, %from : u32, %count : u32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %left = phi u32 [^entry: %count, ^next: %left1]
    %at = phi u32 [^entry: %from, ^next: %at1]
    %place = index i8 %to, %at
    %byte = load volatile u8 %place
    %some = cmp ne u8 %byte, 0
    branch %some, ^next, ^done
  block ^next:
    %at1 = binary add u32 %at, 3
    %left1 = binary sub u32 %left, 1
    branch %left1, ^loop, ^done
  block ^done:
    return i32 0
}
