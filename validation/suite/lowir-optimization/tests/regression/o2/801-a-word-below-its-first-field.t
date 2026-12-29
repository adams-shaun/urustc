# A search compares the first field of a record and then copies the whole
# record. The copy needs both fields, which one load of 8 bytes gets, and the
# field that was compared is the lower half of that.
function @first_match(%from : ptr, %to : ptr, %key : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load u32 %from
    %b_at = index i8 %from, 4
    %b = load u32 %b_at
    %same = cmp eq u32 %a, %key
    branch %same, ^copy, ^done
  block ^copy:
    store u32 %a, %to
    %to_b = index i8 %to, 4
    store u32 %b, %to_b
    jump ^done
  block ^done:
    %r = phi i64 [^entry: 0, ^copy: 1]
    return i64 %r
}

# The first field is less than 3, as its load says. The word is not.
function @limited(%from : ptr, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load below 3 u32 %from
    %b_at = index i8 %from, 4
    %b = load u32 %b_at
    store u32 %a, %to
    %to_b = index i8 %to, 4
    store u32 %b, %to_b
    %word = load i64 %to
    %small = cmp ult i64 %word, 3
    branch %small, ^low, ^high
  block ^low:
    return i64 1
  block ^high:
    %c = convert zext i64 u32 %a
    %d = binary add i64 %c, 10
    return i64 %d
}

# The second field is written between the two loads.
function @changed(%from : ptr, %to : ptr, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %a = load u32 %from
    %b_at = index i8 %from, 4
    store u32 %n, %b_at
    %b = load u32 %b_at
    store u32 %a, %to
    %to_b = index i8 %to, 4
    store u32 %b, %to_b
    return u32 %a
}

global @records : obj<16x8> [binding=internal] = {
  u32 2
  u32 70
  u32 5
  u32 90
}

function @main() -> i32 {
  slot $out : obj<8x8>

  block ^entry:
    %out = addr $out
    %r = addr @records
    %second = index i8 %r, 8
    %x = call i64 @first_match(%r, %out, 5)
    %y = call i64 @first_match(%second, %out, 5)
    %w1 = load i64 %out
    %z = call i64 @limited(%r, %out)
    %w2 = load i64 %out
    %q = call u32 @changed(%r, %out, 6)
    %w3 = load i64 %out
    %e1 = binary xor i64 %w1, 386547056645
    %e2 = binary xor i64 %w2, 300647710722
    %e3 = binary xor i64 %w3, 25769803778
    %y1 = binary xor i64 %y, 1
    %z1 = binary xor i64 %z, 12
    %q1 = convert zext i64 u32 %q
    %q2 = binary xor i64 %q1, 2
    %o1 = binary or i64 %e1, %e2
    %o2 = binary or i64 %o1, %e3
    %o3 = binary or i64 %x, %y1
    %o4 = binary or i64 %o3, %z1
    %o5 = binary or i64 %o4, %q2
    %o6 = binary or i64 %o5, %o2
    %ok = cmp eq i64 %o6, 0
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
