// Inverting a stored relation must leave the original boolean intact.
__attribute__((noinline)) bool record(unsigned x, unsigned y, bool *seen) {
  bool below = x < y;
  *seen = below;
  return !below;
}

__attribute__((noinline)) int signed_test(int x, int y) {
  bool greater = x > y;
  if (!greater) return 7;
  return greater + 2;
}

int main() {
  bool seen = false;
  if (record(0, 0xffffffffU, &seen) || !seen) return 1;
  if (!record(5, 5, &seen) || seen) return 2;
  return signed_test(-1, 1) != 7 || signed_test(3, -4) != 3;
}
