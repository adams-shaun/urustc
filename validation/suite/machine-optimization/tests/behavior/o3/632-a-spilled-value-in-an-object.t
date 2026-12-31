# At O3 the spilled %z can get bytes of $o in the frame: they are no longer read
# by then. But earlier they are the object's. %whole is loaded after %m was
# stored there and %b into its upper half, so it is not %m.
function @f(%k : i64, %b : u32, %x : u32, %c : u32) -> i64 [no_inline=yes] {
  slot $o : obj<16x8>
  block ^entry:
    %o = addr $o
    %high = index inbounds i8 %o, 4
    %m = binary mul i64 %k, 4294967299
    store i64 %m, %o
    store u32 %b, %high
    %whole = load i64 %o
    %odd = binary and u32 %c, 1
    branch %odd, ^one, ^go
  block ^one:
    jump ^go
  block ^go:
    %z = load u32 %o
    %sum = binary add i64 %k, %whole
    %big = cmp ugt u32 %x, 1
    %both = binary and i32 %big, %odd
    branch %both, ^more, ^end
  block ^more:
    %zz = convert zext i64 u32 %z
    %y = binary add i64 %sum, %zz
    jump ^end
  block ^end:
    %r = phi i64 [^go: %sum, ^more: %y]
    store u32 %b, %o
    branch %big, ^last, ^out
  block ^last:
    store u32 %c, %o
    jump ^out
  block ^out:
    return i64 %r
}
function @main() -> i32 {
  block ^entry:
    %a = call i64 @f(5, 7, 0, 0)
    %b = call i64 @f(5, 7, 9, 1)
    %c0 = cmp eq i64 %a, 30064771092
    %c1 = cmp eq i64 %b, 30064771107
    %both = binary and i32 %c0, %c1
    %r = binary xor i32 %both, 1
    return i32 %r
}
