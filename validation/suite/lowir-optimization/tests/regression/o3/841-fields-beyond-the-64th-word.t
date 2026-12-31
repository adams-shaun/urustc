# The state has 1,000 bytes and is copied whole. All that is used lies behind the
# first 512 bytes: the last word, and a counter with its limit in one word that
# is written whole once and changed by halves in the loop. Nothing needs memory
# but the reads of the input.
function @run(%input : ptr, %rounds : u32) -> i64 [no_inline=yes] {
  slot $s : obj<1000x8>
  slot $t : obj<1000x8>
  block ^entry:
    %s = addr $s
    %t = addr $t
    copyobj 1000x8 %input, %s
    %pair = index inbounds u8 %s, 800
    %limit = convert zext i64 u32 %rounds
    %both = binary shl i64 %limit, 32
    store i64 %both, %pair
    copyobj 1000x8 %s, %t
    %count = index inbounds u8 %t, 800
    %end = index inbounds u8 %t, 804
    %last = index inbounds u8 %t, 992
    jump ^test
  block ^test:
    %n = load u32 %count
    %e = load u32 %end
    %more = cmp ult u32 %n, %e
    branch %more, ^body, ^done
  block ^body:
    %next = binary add u32 %n, 1
    store u32 %next, %count
    %w = load i64 %last
    %w3 = binary mul i64 %w, 3
    %w4 = binary xor i64 %w3, %limit
    store i64 %w4, %last
    jump ^test
  block ^done:
    %r = load i64 %last
    %c = load u32 %count
    %cw = convert zext i64 u32 %c
    %sum = binary add i64 %r, %cw
    return i64 %sum
}
# Here all of the object goes on to the caller's memory. One copy of 1,000 bytes
# takes less than 125 loads and stores.
function @change(%out : ptr, %input : ptr, %x : i64) -> void [no_inline=yes] {
  slot $s : obj<1000x8>
  block ^entry:
    %s = addr $s
    copyobj 1000x8 %input, %s
    %first = load i64 %s
    %a = index inbounds u8 %s, 400
    %b = index inbounds u8 %s, 600
    %c = index inbounds u8 %s, 992
    %va = load i64 %a
    %vb = binary add i64 %va, %x
    store i64 %vb, %b
    %vc = binary xor i64 %vb, %first
    store i64 %vc, %c
    store i64 %x, %s
    copyobj 1000x8 %s, %out
    return void
}
function @main() -> i32 [role=entry] {
  slot $src : obj<1000x8>
  slot $dst : obj<1000x8>
  block ^entry:
    %p = addr $src
    zeroinit 1000x8 %p
    %last = index inbounds u8 %p, 992
    store i64 5, %last
    %a = call i64 @run(%p, 3)
    %b = call i64 @run(%p, 0)
    %x = binary add i64 %a, %b
    %d = addr $dst
    call void @change(%d, %p, 9)
    call void @change(%p, %d, 4)
    %end = load i64 %last
    %y = binary add i64 %x, %end
    %ok = cmp eq i64 %y, 139
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
