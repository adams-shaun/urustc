# A small struct lives in one number, and its fields are set one after the
# other: each clears its own bits and sets them again. One `and` clears all of
# them and one `or` sets them. Nothing of the old number is left when every
# field is set.
function @two_of_four(%old : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %a = binary and i32 %old, -256
    %b = binary or i32 %a, 7
    %c = binary and i32 %b, -65281
    %d = binary or i32 %c, 2304
    return i32 %d
}
function @all_of_them(%old : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %a = binary and i32 %old, -65536
    %b = binary or i32 %a, 4660
    %c = binary and i32 %b, 65535
    %d = binary or i32 %c, 1450704896
    return i32 %d
}
# The second part covers some of the first: the bits of the later one count.
function @over_each_other(%old : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = binary and i64 %old, -4096
    %b = binary or i64 %a, 4095
    %c = binary and i64 %b, -256
    %d = binary or i64 %c, 1
    return i64 %d
}
# The number with one field is read as well, so it has to exist.
function @read_between(%old : i32, %to : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %a = binary and i32 %old, -256
    %b = binary or i32 %a, 7
    store i32 %b, %to
    %c = binary and i32 %b, -65281
    %d = binary or i32 %c, 2304
    return i32 %d
}
global @seen : i32 = zero
function @main() -> i32 [role=entry] {
  block ^entry:
    %one = call i32 @two_of_four(-1)
    %one_ok = cmp eq i32 %one, -63225
    %two = call i32 @all_of_them(-1)
    %two_ok = cmp eq i32 %two, 1450709556
    %three = call i64 @over_each_other(-1)
    %three_ok = cmp eq i64 %three, -255
    %four = call i32 @read_between(-1, @seen)
    %four_ok = cmp eq i32 %four, -63225
    %seen = load i32 @seen
    %seen_ok = cmp eq i32 %seen, -249
    %a = select i32 %one_ok, 0, 1
    %b = select i32 %two_ok, %a, 2
    %c = select i32 %three_ok, %b, 3
    %d = select i32 %four_ok, %c, 4
    %e = select i32 %seen_ok, %d, 5
    return i32 %e
}
