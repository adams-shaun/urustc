# A slot for 32 bytes is an `obj<32x32>`.
function @f(%p : ptr) -> void [avx2=yes] {
  slot $x : v256
  block ^entry:
    %y = load v256 %p
    store v256 %y, $x
    return void
}
