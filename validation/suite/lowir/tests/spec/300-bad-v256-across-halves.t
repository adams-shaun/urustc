# AVX2 widens the lanes of one half into both halves of the result, so the
# operation is not the same one in each half.
function @f(%p : ptr) -> void [avx2=yes] {
  block ^entry:
    %x = load v256 %p
    %y = vector v256 pmovzxbw %x
    store v256 %y, %p
    return void
}
