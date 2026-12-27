function @first_shown(%row : ptr) -> u32 {
  block ^entry:
    jump ^head

  block ^head:
    %at = phi i64 [^entry: 0, ^next: %step]
    %sprite = index inbounds i32 %row, %at
    %dots = index inbounds u8 %sprite, 3
    %d = load u8 %dots
    branch %d, ^next, ^bits

  block ^bits:
    %a = load u8 %sprite
    %lo = binary ushr u8 %a, 7
    %hip = index inbounds u8 %sprite, 1
    %b = load u8 %hip
    %hi = binary ushr u8 %b, 7
    %none = cmp eq u8 %lo, 0
    branch %none, ^second, ^found

  block ^second:
    %none2 = cmp eq u8 %hi, 0
    branch %none2, ^next, ^found

  block ^next:
    %step = binary add nowrap i64 %at, 1
    %more = cmp ult i64 %step, 8
    branch %more, ^head, ^out

  block ^found:
    %h2 = binary shl u8 %hi, 1
    %x = binary or u8 %lo, %h2
    %pal = index inbounds u8 %sprite, 2
    %p = load u8 %pal
    %y = binary xor u8 %x, %p
    %shown = convert zext u32 u8 %y
    %first = cmp eq i64 %at, 0
    %flag = convert trunc u32 i64 %first
    %high = binary shl u32 %flag, 8
    %r = binary or u32 %shown, %high
    return u32 %r

  block ^out:
    return u32 99
}

function @first_match(%links : ptr, %key : u32) -> u32 {
  block ^entry:
    jump ^head

  block ^head:
    %at = phi i64 [^entry: 0, ^next: %step]
    %link = index inbounds ptr %links, %at
    %node = load ptr %link
    %missing = cmp eq ptr %node, 0
    branch %missing, ^out, ^look

  block ^look:
    %seen = load u32 %node
    %other = cmp ne u32 %seen, %key
    branch %other, ^next, ^out

  block ^next:
    %step = binary add nowrap i64 %at, 1
    %more = cmp ult i64 %step, 4
    branch %more, ^head, ^out

  block ^out:
    %which = phi i64 [^head: 9, ^look: %at, ^next: 9]
    %r = convert trunc u32 i64 %which
    return u32 %r
}
