# Three rounds with calls and branches of their own. Five ways lead back to the
# test of the counter, and two into the loop, both with zero.
global @log : i64 [binding=internal] = zero

function @note(%x : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %old = load i64 @log
    %turned = binary mul i64 %old, 31
    %new = binary add i64 %turned, %x
    store i64 %new, @log
    return void
}

function @three(%p : ptr, %early : i64) -> void [no_inline=yes] {
  block ^entry:
    branch %early, ^noted, ^plain
  block ^noted:
    call void @note(%early)
    jump ^head
  block ^plain:
    call void @note(1)
    jump ^head
  block ^head:
    %i = phi i32 [^noted: 0, ^plain: 0, ^zero: %next, ^small: %next, ^large: %next, ^odd: %next, ^even: %next]
    %go = cmp lt i32 %i, 3
    branch %go, ^round, ^done
  block ^round:
    %next = binary add i32 %i, 1
    %v = load i64 %p
    %half = binary ushr i64 %v, 1
    store i64 %half, %p
    branch %v, ^some, ^zero
  block ^zero:
    call void @note(100)
    jump ^head
  block ^some:
    %few = cmp ult i64 %v, 10
    branch %few, ^small, ^many
  block ^small:
    call void @note(200)
    jump ^head
  block ^many:
    %much = cmp ugt i64 %v, 40
    branch %much, ^large, ^between
  block ^large:
    call void @note(300)
    jump ^head
  block ^between:
    %low = binary and i64 %v, 1
    branch %low, ^odd, ^even
  block ^odd:
    call void @note(%v)
    jump ^head
  block ^even:
    call void @note(%half)
    jump ^head
  block ^done:
    return void
}

function @main() -> i32 [role=entry] {
  slot $s : obj<8x8>
  block ^entry:
    %p = addr $s
    store i64 45, %p
    call void @three(%p, 0)
    call void @three(%p, 7)
    %r = load i64 @log
    %ok = cmp eq i64 %r, 294089204940
    %bad = binary xor i32 %ok, 1
    return i32 %bad
}
