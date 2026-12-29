# A switch costs a Wasm site its range test and its table, not a comparison for
# each case: this callee of one switch goes inline at both sites.
target wasm32 1

function @field(%p : ptr, %k : i64) -> i64 {
  block ^entry:
    switch %k, ^other, 0:^b0, 1:^b0, 2:^b0, 3:^b0, 4:^b0, 5:^b0, 6:^b0, 7:^b0, 8:^b0, 9:^b0, 10:^b0, 11:^b0, 12:^b0, 13:^b0, 14:^b1, 15:^b1, 16:^b1, 17:^b1, 18:^b1, 19:^b1, 20:^b1, 21:^b1, 22:^b1, 23:^b1, 24:^b1, 25:^b1, 26:^b1, 27:^b1, 28:^b2, 29:^b2, 30:^b2, 31:^b2, 32:^b2, 33:^b2, 34:^b2, 35:^b2, 36:^b2, 37:^b2, 38:^b2, 39:^b2
  block ^b0:
    %f0 = index i8 %p, 8
    %v0 = load typed i64 %f0
    return i64 %v0
  block ^b1:
    %f1 = index i8 %p, 16
    %v1 = load typed i64 %f1
    return i64 %v1
  block ^b2:
    %f2 = index i8 %p, 40
    %v2 = load typed i64 %f2
    return i64 %v2
  block ^other:
    return i64 0
}

function @first(%p : ptr, %q : ptr) -> i64 {
  block ^entry:
    %k = load typed i64 %q
    %r = call i64 @field(%p, %k)
    %t = binary add i64 %r, 1
    return i64 %t
}

function @second(%p : ptr, %q : ptr) -> i64 {
  block ^entry:
    %k = load typed i64 %q
    %r = call i64 @field(%p, %k)
    %t = binary xor i64 %r, 5
    return i64 %t
}
