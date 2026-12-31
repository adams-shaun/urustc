# Up to 4 bytes of a word are read: 4 at once if they fit, else 2, then 1. The end
# is the smaller one of 4 and %room. Where 4 fit, the end is 4, and the place is 4
# from there on, so nothing is left to ask.
function @read(%p : ptr, %room : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %over = cmp ugt i64 %room, 4
    branch %over, ^all, ^some
  block ^all:
    jump ^start
  block ^some:
    jump ^start
  block ^start:
    %end = phi i64 [^all: 4, ^some: %room]
    %four = cmp ult i64 3, %end
    branch %four, ^read4, ^then2
  block ^read4:
    %w = load u32 %p
    %ww = convert zext i64 u32 %w
    jump ^then2
  block ^then2:
    %out = phi i64 [^start: 0, ^read4: %ww]
    %at = phi i64 [^start: 0, ^read4: 4]
    %at1 = binary add i64 %at, 1
    %two = cmp ult i64 %at1, %end
    branch %two, ^read2, ^then1
  block ^read2:
    %hp = index inbounds u8 %p, %at
    %h = load u16 %hp
    %hh = convert zext i64 u16 %h
    %hs = binary mul i64 %at, 8
    %hv = binary shl i64 %hh, %hs
    %out2 = binary or i64 %out, %hv
    %at2 = binary add i64 %at, 2
    jump ^then1
  block ^then1:
    %out3 = phi i64 [^then2: %out, ^read2: %out2]
    %at3 = phi i64 [^then2: %at, ^read2: %at2]
    %one = cmp ult i64 %at3, %end
    branch %one, ^read1, ^done
  block ^read1:
    %bp = index inbounds u8 %p, %at3
    %b = load u8 %bp
    %bb = convert zext i64 u8 %b
    %bs = binary mul i64 %at3, 8
    %bv = binary shl i64 %bb, %bs
    %out4 = binary or i64 %out3, %bv
    jump ^done
  block ^done:
    %r = phi i64 [^then1: %out3, ^read1: %out4]
    return i64 %r
}
# The end can be 6 here. Where 4 fit, two more may.
function @control(%p : ptr, %room : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %over = cmp ugt i64 %room, 6
    branch %over, ^all, ^some
  block ^all:
    jump ^start
  block ^some:
    jump ^start
  block ^start:
    %end = phi i64 [^all: 6, ^some: %room]
    %four = cmp ult i64 3, %end
    branch %four, ^read4, ^then2
  block ^read4:
    %w = load u32 %p
    %ww = convert zext i64 u32 %w
    jump ^then2
  block ^then2:
    %out = phi i64 [^start: 0, ^read4: %ww]
    %at = phi i64 [^start: 0, ^read4: 4]
    %at1 = binary add i64 %at, 1
    %two = cmp ult i64 %at1, %end
    branch %two, ^read2, ^done
  block ^read2:
    %hp = index inbounds u8 %p, %at
    %h = load u16 %hp
    %hh = convert zext i64 u16 %h
    %hs = binary mul i64 %at, 8
    %hv = binary shl i64 %hh, %hs
    %out2 = binary or i64 %out, %hv
    jump ^done
  block ^done:
    %r = phi i64 [^then2: %out, ^read2: %out2]
    return i64 %r
}
global @bytes : obj<8x1> [binding=internal] = {
  u8 1
  u8 2
  u8 3
  u8 4
  u8 5
  u8 6
  u8 7
  u8 8
}
function @main() -> i32 [role=entry] {
  block ^entry:
    %p = addr @bytes
    %a0 = call i64 @read(%p, 0)
    %a1 = call i64 @read(%p, 1)
    %a2 = call i64 @read(%p, 2)
    %a3 = call i64 @read(%p, 3)
    %a4 = call i64 @read(%p, 4)
    %a9 = call i64 @read(%p, 9)
    %b3 = call i64 @control(%p, 3)
    %b5 = call i64 @control(%p, 5)
    %b9 = call i64 @control(%p, 9)
    %s1 = binary mul i64 %a1, 3
    %s2 = binary mul i64 %a2, 5
    %s3 = binary mul i64 %a3, 7
    %s4 = binary mul i64 %a4, 11
    %s9 = binary mul i64 %a9, 13
    %t1 = binary add i64 %a0, %s1
    %t2 = binary add i64 %t1, %s2
    %t3 = binary add i64 %t2, %s3
    %t4 = binary add i64 %t3, %s4
    %t9 = binary add i64 %t4, %s9
    %u3 = binary mul i64 %b3, 17
    %u5 = binary mul i64 %b5, 19
    %u9 = binary mul i64 %b9, 23
    %v3 = binary add i64 %t9, %u3
    %v5 = binary add i64 %v3, %u5
    %v9 = binary add i64 %v5, %u9
    %ok = cmp eq i64 %v9, 152230969458274
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
