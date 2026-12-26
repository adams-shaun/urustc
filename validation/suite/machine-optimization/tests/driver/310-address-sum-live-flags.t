// The address calculation must preserve the low-bit test used by the branch.
__attribute__((noinline)) int left(char *p, int bit) { return *p + bit; }
__attribute__((noinline)) int right(char *p, int bit) { return *p - bit - 1; }

__attribute__((noinline)) int choose(char *p, int x, long n) {
  int bit = x & 1;
  p += n;
  return bit ? left(p, bit) : right(p, bit);
}

int main() {
  char data[] = {3, 7, 11, 15};
  return choose(data, 2, 1) != 6 || choose(data + 2, 3, -1) != 8;
}
