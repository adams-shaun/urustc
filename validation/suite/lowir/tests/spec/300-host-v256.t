# Two halves of 16 bytes in one value. Only a function with `avx2` has them.
function @types(%p : ptr, %q : ptr, %n : i64) -> void [avx2=yes] {
  slot $kept : obj<32x32>
  block ^entry:
    %first = load v256 %p
    store v256 %first, $kept
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi v256 [^entry: 0, ^loop: %more]
    %at = index i64 %q, %i
    %x = load v256 %at
    %same = copy v256 %x
    %more = vector v256 paddq %sum, %same
    %next = binary add i64 %i, 4
    %again = cmp ult i64 %next, %n
    branch %again, ^loop, ^done
  block ^done:
    store volatile v256 %more, %p
    store v256 0, %q
    return void
}

function @shapes(%a : v128, %b : v128, %p : ptr) -> i32 [avx2=yes] {
  block ^entry:
    %x = vector pair %a, %b
    %y = vector pair %b, 0
    %zero = vector v256 pzero
    %unary = vector v256 pabsb %x
    %binary = vector v256 pshufb %unary, %y
    %shifted = vector v256 palignr %binary, %zero, 15
    %swapped = vector v256 pshufd %shifted, 27
    %blended = vector v256 pblendvb %swapped, %x, %y
    %fused = vector v256 fmaddps %blended, %x, %y
    %halves = vector vperm2i128 %fused, %x, 33
    %low = vector low %halves
    %high = vector high %halves
    %both = vector pxor %low, %high
    store v128 %both, %p
    %mask = vector v256 pmovmskb %halves
    %signs = vector v256 movmskps %halves
    %test = vector v256 ptestz %halves, %x
    %some = binary or i32 %mask, %signs
    %all = binary or i32 %some, %test
    return i32 %all
}
