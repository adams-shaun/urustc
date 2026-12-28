# Without `avx2` metadata a function has no register of 32 bytes.
function @f(%p : ptr) -> void {
  block ^entry:
    %x = load v256 %p
    store v256 %x, %p
    return void
}
