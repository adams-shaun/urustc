# Nothing jumps to ^kept, but its address is stored, so it stays. Only it reads
# %y as the first argument of @four. %y arrives in the entry all the same: on its
# way to a register it must not replace %x, which ^plain still reads.
global @table : obj<8x8> [binding=internal] = {
  ptr addr @kept
}
declare global @kept : i8 [binding=internal]
function @four(%a : i64, %b : i64, %c : i64, %d : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s = binary add i64 %a, %b
    %t = binary add i64 %s, %c
    %u = binary add i64 %t, %d
    return i64 %u
}
function @f(%x : i64, %y : i64, %z : i64, %w : i64, %v : i64, %known : i32) -> i64 [no_inline=yes] {
  code_label @kept = ^kept
  block ^entry:
    branch %known, ^call, ^plain
  block ^plain:
    %r = binary sub i64 %x, 4
    return i64 %r
  block ^kept:
    jump ^call
  block ^call:
    %first = phi i64 [^kept: %y, ^entry: %z]
    %n = call i64 @four(%first, %w, 3, %first)
    %all = binary add i64 %w, 1
    return i64 %all
}
function @main() -> i32 {
  block ^entry:
    %a = call i64 @f(100, 200, 300, 400, 500, 0)
    %b = call i64 @f(100, 200, 300, 400, 500, 1)
    %c0 = cmp eq i64 %a, 96
    %c1 = cmp eq i64 %b, 401
    %both = binary and i32 %c0, %c1
    %r = binary xor i32 %both, 1
    return i32 %r
}
