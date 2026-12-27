# While a function runs, the object behind an exclusive pointer is written only
# through pointers that are derived from it. A store through a pointer from
# memory leaves it alone, unless that pointer can be derived as well.
global @names : obj<32x8> = {
  zero 32
}
global @own : obj<32x8> = {
  zero 32
}

# The first load is still good after the store.
function @unrelated(%own : ptr [alias=exclusive, object_bytes=8], %list : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %before = load i64 %own
    %from = load ptr %list
    store i64 7, %from
    %after = load i64 %own
    %both = binary add i64 %before, %after
    return i64 %both
}

# The place of the data and the number of the element stay the same in the
# loop, although each round stores through a pointer that was loaded.
function @clear(%list : ptr [alias=exclusive, object_bytes=16], %rounds : i64) -> void [no_inline=yes] {
  block ^entry:
    %some = cmp ne i64 %rounds, 0
    branch %some, ^round, ^done

  block ^round:
    %at = phi i64 [^entry: 0, ^round: %up]
    %data = load ptr %list
    %held = index i8 %list, 8
    %step = load i64 %held
    %place = index i64 %data, %at
    store i64 %step, %place
    %up = binary add i64 %at, 1
    %again = cmp ne i64 %up, %rounds
    branch %again, ^round, ^done

  block ^done:
    return void
}

function @first(%list : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    %from = load ptr %list
    return ptr %from
}

# The pointer was stored before the call, which returns it.
function @handed_on(%own : ptr [alias=exclusive, object_bytes=8], %list : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    store ptr %own, %list
    %from = call ptr @first(%list)
    %before = load i64 %own
    store i64 7, %from
    %after = load i64 %own
    %both = binary add i64 %before, %after
    return i64 %both
}

function @add_one(%at : ptr) -> void [no_inline=yes] {
  block ^entry:
    %old = load i64 %at
    %new = binary add i64 %old, 1
    store i64 %new, %at
    return void
}

# The called function writes the object and forgets the pointer. So no pointer in
# memory is derived from it afterwards.
function @lent(%own : ptr [alias=exclusive, object_bytes=8], %list : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    call void @add_one(%own)
    %before = load i64 %own
    %from = load ptr %list
    store i64 7, %from
    %after = load i64 %own
    %both = binary add i64 %before, %after
    return i64 %both
}

function @put_down(%at : ptr, %list : ptr) -> void [no_inline=yes] {
  block ^entry:
    store ptr %at, %list
    return void
}

# This one keeps it.
function @kept(%own : ptr [alias=exclusive, object_bytes=8], %list : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    call void @put_down(%own, %list)
    %before = load i64 %own
    %from = load ptr %list
    store i64 7, %from
    %after = load i64 %own
    %both = binary add i64 %before, %after
    return i64 %both
}

# The chosen pointer is equal to `%other` in both cases, but in one of them it
# is derived from `%own`. `%other` cannot take its place.
function @chosen(%own : ptr [alias=exclusive, object_bytes=8], %other : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %same = cmp eq ptr %own, %other
    branch %same, ^mine, ^theirs

  block ^mine:
    jump ^then

  block ^theirs:
    jump ^then

  block ^then:
    %chosen = phi ptr [^mine: %own, ^theirs: %other]
    store i64 1, %own
    store i64 2, %chosen
    %seen = load i64 %own
    return i64 %seen
}

# The loop ends when the pointer is equal to `%end`, and is derived from `%own`
# all the same.
function @walked(%own : ptr [alias=exclusive, object_bytes=32], %end : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %at = phi ptr [^entry: %own, ^round: %next]
    %next = index i64 %at, 1
    %left = cmp ne ptr %next, %end
    branch %left, ^round, ^done

  block ^done:
    %last = index i64 %own, 3
    store i64 1, %last
    store i64 2, %next
    %seen = load i64 %last
    return i64 %seen
}

# `%again` is `%own`. While an optimizer puts one in place of the other, `%again`
# may have users and no definition. That does not make it a different object.
function @read_back(%own : ptr [alias=exclusive, object_bytes=8], %list : ptr, %other : ptr, %which : i64) -> i64 [no_inline=yes] {
  block ^entry:
    store ptr %own, %list
    %again = load ptr %list
    store i64 1, %own
    %first = cmp eq i64 %which, 0
    %one = select ptr %first, %again, %other
    store i64 2, %one
    %seen = load i64 %own
    return i64 %seen
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %own = addr @own
    %names = addr @names
    %list = index i64 %names, 2
    store i64 5, %own
    store ptr %names, %list
    %ten = call i64 @unrelated(%own, %list)
    %even = call i64 @lent(%own, %list)
    %held = index i64 %list, 1
    store i64 3, %held
    call void @clear(%list, 2)
    %second = index i64 %names, 1
    %three = load i64 %second
    %twelve = call i64 @handed_on(%own, %list)
    store i64 30, %own
    %most = call i64 @kept(%own, %list)
    %two = call i64 @chosen(%own, %own)
    %end = index i64 %own, 3
    %too = call i64 @walked(%own, %end)
    %back = call i64 @read_back(%own, %list, %names, 0)
    %a = binary add i64 %ten, %three
    %a2 = binary add i64 %a, %even
    %a3 = binary add i64 %a2, %most
    %b = binary add i64 %a3, %twelve
    %c = binary shl i64 %two, 2
    %d = binary add i64 %c, %too
    %e = binary shl i64 %d, 5
    %f = binary xor i64 %b, %e
    %f2 = binary xor i64 %back, 2
    %f3 = binary or i64 %f, %f2
    %g = convert trunc i32 i64 %f3
    return i32 %g
}
