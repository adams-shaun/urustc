# The calling conventions have no rule for a v256 value.
function @f(%x : v256, %p : ptr) -> void [avx2=yes] {
  block ^entry:
    store v256 %x, %p
    return void
}
