# A buffer of %count elements is given back if it has any. Its size cannot wrap,
# so it is not zero either, and needs no test of its own.
global @given : i64 = 0

function @give(%size : i64) -> void [no_inline=yes] {
  block ^entry:
    %old = load i64 @given
    %new = binary add i64 %old, %size
    store i64 %new, @given
    return void
}

function @release(%count : i64) -> void [no_inline=yes] {
  block ^entry:
    %none = cmp eq i64 %count, 0
    branch %none, ^done, ^some

  block ^some:
    %size = binary mul exact i64 %count, 12
    branch %size, ^has, ^done

  block ^has:
    call void @give(%size)
    jump ^done

  block ^done:
    return void
}

# This product can wrap: 2^62 elements of 4 bytes are none.
function @release_wrapping(%count : i64) -> void [no_inline=yes] {
  block ^entry:
    %none = cmp eq i64 %count, 0
    branch %none, ^done, ^some

  block ^some:
    %size = binary mul i64 %count, 4
    branch %size, ^has, ^done

  block ^has:
    call void @give(%size)
    jump ^done

  block ^done:
    return void
}

# The order of unsigned products is the order of the counts, and a part of the
# size is a multiple of the count. The largest size here is past every signed
# number.
function @fits(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %size = binary mul exact i64 %count, 12
    %small = cmp ule i64 %size, 60
    return i64 %small
}

function @words(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %size = binary mul exact i64 %count, 12
    %words = binary udiv i64 %size, 4
    return i64 %words
}

function @main() -> i32 {
  block ^entry:
    call void @release(0)
    call void @release(5)
    call void @release_wrapping(4611686018427387904)
    call void @release_wrapping(1)
    %given = load i64 @given
    %a = call i64 @fits(5)
    %b = call i64 @fits(6)
    %c = call i64 @fits(1152921504606846976)
    %d = call i64 @words(1152921504606846976)
    %aa = binary mul i64 %a, 100
    %bb = binary mul i64 %b, 1000
    %cc = binary mul i64 %c, 10000
    %x = binary add i64 %given, %aa
    %y = binary add i64 %x, %bb
    %z = binary add i64 %y, %cc
    %all = binary xor i64 %z, %d
    %wrong = cmp ne i64 %all, 3458764513820541092
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
