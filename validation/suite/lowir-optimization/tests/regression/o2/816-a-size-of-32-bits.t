# Where addresses have 32 bits, so has a size. A `u32` is unsigned, so `nowrap`
# says of its product what `exact` says of an `i64`: no bit is lost.
global @given : u32 = 0

function @give(%size : u32) -> void [no_inline=yes] {
  block ^entry:
    %old = load u32 @given
    %new = binary add u32 %old, %size
    store u32 %new, @given
    return void
}

function @release(%count : u32) -> void [no_inline=yes] {
  block ^entry:
    %none = cmp eq u32 %count, 0
    branch %none, ^done, ^some

  block ^some:
    %size = binary mul nowrap u32 %count, 12
    branch %size, ^has, ^done

  block ^has:
    call void @give(%size)
    jump ^done

  block ^done:
    return void
}

# This product can wrap: 2^30 elements of 4 bytes are none.
function @release_wrapping(%count : u32) -> void [no_inline=yes] {
  block ^entry:
    %none = cmp eq u32 %count, 0
    branch %none, ^done, ^some

  block ^some:
    %size = binary mul u32 %count, 4
    branch %size, ^has, ^done

  block ^has:
    call void @give(%size)
    jump ^done

  block ^done:
    return void
}

# The largest size here is past every signed number.
function @fits(%count : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %size = binary mul nowrap u32 %count, 12
    %small = cmp ule u32 %size, 60
    return u32 %small
}

function @words(%count : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %size = binary mul nowrap u32 %count, 12
    %words = binary udiv u32 %size, 4
    return u32 %words
}

# A clamp goes on with the product, so it is the product that it compares.
function @clamped(%x : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %product = binary mul nowrap i32 %x, 3
    %over = cmp gt i32 %product, 127
    %low = select i32 %over, 127, %product
    return i32 %low
}

function @main() -> i32 {
  block ^entry:
    call void @release(0)
    call void @release(5)
    call void @release_wrapping(1073741824)
    call void @release_wrapping(1)
    %given = load u32 @given
    %a = call u32 @fits(5)
    %b = call u32 @fits(6)
    %c = call u32 @fits(268435456)
    %d = call u32 @words(268435456)
    %aa = binary mul u32 %a, 100
    %bb = binary mul u32 %b, 1000
    %cc = binary mul u32 %c, 10000
    %x = binary add u32 %given, %aa
    %y = binary add u32 %x, %bb
    %z = binary add u32 %y, %cc
    %all = binary xor u32 %z, %d
    %sizes = cmp ne u32 %all, 805306532
    %e = call i32 @clamped(42)
    %f = call i32 @clamped(43)
    %ef = binary add i32 %e, %f
    %limits = cmp ne i32 %ef, 253
    %wrong = binary or i64 %sizes, %limits
    %status = convert trunc i32 i64 %wrong
    return i32 %status
}
