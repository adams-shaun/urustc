# A large object moves one place further within itself, by way of a second slot. The
# two copies cannot become one: its ends would overlap, which `copyobj` forbids.
global @from : obj<200x8> = {
  i64 1
  i64 2
  i64 3
  i64 4
  i64 5
  i64 6
  i64 7
  i64 8
  i64 9
  i64 0
  zero 120
}
global @to : obj<200x8> = zero

function @further(%p : ptr, %q : ptr) -> void [no_inline=yes] {
  slot $whole : obj<200x8>
  slot $part : obj<192x8>
  block ^entry:
    copyobj 200x8 %p, $whole
    store i64 7, $whole
    copyobj 192x8 $whole, $part
    %whole = addr $whole
    %next = index inbounds u8 %whole, 8
    copyobj 192x8 $part, %next
    copyobj 200x8 $whole, %q
    return void
}

# The part travels in an object with a tag, as the payload of a `Result` does.
# Its reader can take the original, which leaves the two copies from above.
function @beside_a_tag(%p : ptr, %q : ptr) -> void [no_inline=yes] {
  slot $whole : obj<200x8>
  slot $tagged : obj<200x8>
  slot $part : obj<192x8>
  block ^entry:
    copyobj 200x8 %p, $whole
    %whole = addr $whole
    store i64 7, %whole
    %tagged = addr $tagged
    store i64 0, %tagged
    %payload = index inbounds u8 %tagged, 8
    copyobj 192x8 %whole, %payload
    copyobj 192x8 %payload, $part
    %next = index inbounds u8 %whole, 8
    copyobj 192x8 $part, %next
    copyobj 200x8 $whole, %q
    return void
}

# From one object into another, a single copy is enough.
function @apart(%p : ptr, %q : ptr) -> void [no_inline=yes] {
  slot $first : obj<200x8>
  slot $part : obj<192x8>
  slot $second : obj<200x8>
  block ^entry:
    copyobj 200x8 %p, $first
    store i64 7, $first
    copyobj 192x8 $first, $part
    copyobj 200x8 %p, $second
    %second = addr $second
    %next = index inbounds u8 %second, 8
    copyobj 192x8 $part, %next
    copyobj 200x8 $second, %q
    return void
}

# The first ten numbers as digits.
function @digits(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^each

  block ^each:
    %k = phi i64 [^entry: 0, ^each: %up]
    %sum = phi i64 [^entry: 0, ^each: %more]
    %place = index i64 %p, %k
    %one = load i64 %place
    %ten = binary mul i64 %sum, 10
    %more = binary add i64 %ten, %one
    %up = binary add i64 %k, 1
    %done = cmp eq i64 %up, 10
    branch %done, ^end, ^each

  block ^end:
    return i64 %more
}

function @main() -> i32 [role=entry] {
  block ^entry:
    call void @further(@from, @to)
    %a = call i64 @digits(@to)
    %a_ok = cmp eq i64 %a, 7723456789
    branch %a_ok, ^tag, ^wrong

  block ^tag:
    call void @beside_a_tag(@from, @to)
    %b = call i64 @digits(@to)
    %b_ok = cmp eq i64 %b, 7723456789
    branch %b_ok, ^other, ^wrong

  block ^other:
    call void @apart(@from, @to)
    %c = call i64 @digits(@to)
    %c_ok = cmp eq i64 %c, 1723456789
    %code = select i32 %c_ok, 0, 3
    return i32 %code

  block ^wrong:
    return i32 1
}
