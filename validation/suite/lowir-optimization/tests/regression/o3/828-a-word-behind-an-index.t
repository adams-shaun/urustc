# One arm hands on all of what `make` wrote, the other a new tag and the rest. The
# slot can be the result itself only if nothing looks between the two.
function @make(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=40], %x : i64) -> void [no_inline=yes] {
  block ^entry:
    store i64 %x, %out
    %p1 = index inbounds i64 %out, 1
    store i64 11, %p1
    %p2 = index inbounds i64 %out, 2
    store i64 12, %p2
    %p3 = index inbounds i64 %out, 3
    store i64 13, %p3
    %p4 = index inbounds i64 %out, 4
    store i64 14, %p4
    return void
}

# Nothing does.
function @handed_on(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=40], %x : i64, %i : i64) -> void [no_inline=yes] {
  slot $made : obj<40x8>
  block ^entry:
    %made = addr $made
    call void @make(%made, %x)
    %tag = load i64 $made
    %ok = cmp ne i64 %tag, 0
    branch %ok, ^all, ^part
  block ^all:
    copyobj 40x8 $made, %out
    return void
  block ^part:
    store i64 5, %out
    %from = index inbounds i64 %made, 1
    %to = index inbounds i64 %out, 1
    copyobj 32x8 %from, %to
    return void
}

# The copy of the rest writes over this word, unless it is the tag.
function @written_behind_an_index(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=40], %x : i64, %i : i64) -> void [no_inline=yes] {
  slot $made : obj<40x8>
  block ^entry:
    %made = addr $made
    call void @make(%made, %x)
    %tag = load i64 $made
    %ok = cmp ne i64 %tag, 0
    branch %ok, ^all, ^part
  block ^all:
    copyobj 40x8 $made, %out
    return void
  block ^part:
    store i64 5, %out
    %any = index inbounds i64 %out, %i
    store i64 77, %any
    %from = index inbounds i64 %made, 1
    %to = index inbounds i64 %out, 1
    copyobj 32x8 %from, %to
    return void
}

# This may read the old tag.
function @read_behind_an_index(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=40], %x : i64, %i : i64, %seen : ptr) -> void [no_inline=yes] {
  slot $made : obj<40x8>
  block ^entry:
    %made = addr $made
    call void @make(%made, %x)
    %tag = load i64 $made
    %ok = cmp ne i64 %tag, 0
    branch %ok, ^all, ^part
  block ^all:
    copyobj 40x8 $made, %out
    return void
  block ^part:
    store i64 5, %out
    %any = index inbounds i64 %made, %i
    %word = load i64 %any
    store i64 %word, %seen
    %from = index inbounds i64 %made, 1
    %to = index inbounds i64 %out, 1
    copyobj 32x8 %from, %to
    return void
}

function @main() -> i32 {
  slot $a : obj<40x8>
  slot $seen : i64
  block ^entry:
    %a = addr $a
    call void @written_behind_an_index(%a, 0, 2)
    %p = index inbounds i64 %a, 2
    %kept = load i64 %p
    %wrong = cmp ne i64 %kept, 12
    %s = addr $seen
    store i64 9, %s
    call void @read_behind_an_index(%a, 0, 0, %s)
    %old = load i64 %s
    %changed = cmp ne i64 %old, 0
    %both = binary or i1 %wrong, %changed
    call void @handed_on(%a, 0, 0)
    %q = load i64 %p
    %lost = cmp ne i64 %q, 12
    %any = binary or i1 %both, %lost
    %r = convert zext i32 i1 %any
    return i32 %r
}
