// The subtraction may wrap. Only exact equality makes its unsigned result < 1.
using Size = unsigned long;

__attribute__((noinline)) int found(long value) { return value ? 7 : 11; }
__attribute__((noinline)) int grow(Size n, Size cap) {
  if (cap - n < 1) return 0;
  return found(1);
}
__attribute__((noinline)) int positive(long n) {
  if (n >= 1) return found(n);
  return 0;
}
__attribute__((noinline)) int least(long n) {
  if (n == (-9223372036854775807L - 1)) return found(n);
  return 0;
}

int main() {
  return grow(0, 0) || grow(2, 1) != 7 || grow(3, 4) != 7 ||
         positive(-1) || positive(0) || positive(1) != 7 ||
         least(-9223372036854775807L - 1) != 7 || least(1);
}
