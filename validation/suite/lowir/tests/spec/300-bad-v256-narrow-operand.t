function @f(%x : v128, %p : ptr) -> void [avx2=yes] {
  block ^entry:
    %y = vector v256 paddb %x, %x
    store v256 %y, %p
    return void
}
