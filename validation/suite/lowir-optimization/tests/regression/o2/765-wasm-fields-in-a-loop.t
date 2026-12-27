# A WebAssembly load has an offset, which is added without wrapping. It can take
# the place of a field in an allocation, so the field needs no address of its
# own.
target wasm32 1

# Each pass reads three fields of the machine.
function @run(%machine : ptr, %bytes : ptr, %size : i32) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %at = phi i32 [^entry: 0, ^next: %step]
    %state = phi u32 [^entry: 1, ^next: %new]
    %place = index inbounds u8 %bytes, %at
    %byte = load u8 %place
    %wide = convert zext u32 u8 %byte
    %sum = binary add u32 %state, %wide
    %table0 = index inbounds u8 %machine, 4
    %table = load ptr %table0
    %length0 = index inbounds u8 %machine, 8
    %length = load u32 %length0
    %inside = cmp ult u32 %sum, %length
    branch %inside, ^look, ^done
  block ^look:
    %entry = index inbounds u32 %table, %sum
    %new = load u32 %entry
    %last0 = index inbounds u8 %machine, 72
    %last = load u32 %last0
    store u8 0, %place
    %special = cmp ule u32 %new, %last
    branch %special, ^done, ^next
  block ^next:
    %step = binary add i32 %at, 1
    %more = cmp lt i32 %step, %size
    branch %more, ^head, ^done
  block ^done:
    %result = phi u32 [^head: 0, ^look: %new, ^next: %new]
    return u32 %result
}

# This address may wrap, so the load needs the sum. Compute it once.
function @wraps(%machine : ptr, %bytes : ptr, %size : i32) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %at = phi i32 [^entry: 0, ^head: %step]
    %total = phi u32 [^entry: 0, ^head: %sum]
    %field = index u8 %machine, 72
    %one = load u32 %field
    %place = index inbounds u32 %bytes, %at
    store u32 %one, %place
    %sum = binary add u32 %total, %one
    %step = binary add i32 %at, 1
    %more = cmp lt i32 %step, %size
    branch %more, ^head, ^done
  block ^done:
    return u32 %sum
}

# The address itself is stored.
function @held(%machine : ptr, %places : ptr, %size : i32) -> void [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %at = phi i32 [^entry: 0, ^head: %step]
    %field = index inbounds u8 %machine, 72
    %place = index inbounds ptr %places, %at
    store ptr %field, %place
    %step = binary add i32 %at, 1
    %more = cmp lt i32 %step, %size
    branch %more, ^head, ^done
  block ^done:
    return void
}

# Both halves of the copy lie in their objects.
function @moved(%to : ptr, %from : ptr) -> u32 [no_inline=yes] {
  slot $pair : obj<8x4>
  block ^entry:
    %local = addr $pair
    copyobj 8x4 %from, %local
    %second = index u8 %local, 4
    %old = load u32 %second
    %new = binary add u32 %old, 1
    store u32 %new, %second
    copyobj 8x4 %local, %to
    return u32 %old
}
