function @f(%p : ptr) -> void [avx2=yes] {
  block ^entry:
    %x = load v256 %p
    %y = vector paddb %x, %x
    store v128 %y, %p
    return void
}
