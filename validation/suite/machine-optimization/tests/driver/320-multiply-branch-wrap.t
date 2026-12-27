// Zero must refer to the product at the original width, including wraparound.
__attribute__((noinline)) int mark(unsigned long n) { return int(n & 15) + 1; }

__attribute__((noinline)) int narrow(unsigned n) {
  unsigned bytes = n * 8;
  return bytes ? mark(bytes) : 0;
}

__attribute__((noinline)) int wide(unsigned long n) {
  unsigned long bytes = n * 2;
  return bytes ? mark(bytes) : 0;
}

__attribute__((noinline)) int odd(unsigned long n) {
  unsigned long bytes = n * 3;
  return bytes ? mark(bytes) : 0;
}

__attribute__((noinline)) int scaled(unsigned long n) {
  unsigned long bytes = n * 24;
  return bytes ? mark(bytes) : 0;
}

int main() {
  return narrow(0) || narrow(1U << 29) || narrow(3) != 9 ||
         wide(1UL << 63) || wide(1UL << 31) != 1 || wide(5) != 11 ||
         scaled(1UL << 61) || scaled(1UL << 60) != 1 || scaled(3) != 9 ||
         odd(0) || odd(1UL << 63) != 1;
}
