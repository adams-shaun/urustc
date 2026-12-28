function @f(%c : i1, %p : ptr) -> void [avx2=yes] {
  block ^entry:
    %x = load v256 %p
    %y = select v256 %c, %x, 0
    store v256 %y, %p
    return void
}
