target aarch64 1
function @f(%p : ptr) -> void [avx2=yes] {
  block ^entry:
    %x = load v256 %p
    store v256 %x, %p
    return void
}
