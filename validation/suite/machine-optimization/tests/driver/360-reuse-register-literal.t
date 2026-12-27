// Check both halves of a repeated literal and the value after a call.
using Word = unsigned long;
__attribute__((noinline)) Word check(Word a, Word b) { return a ^ (b + 1); }
__attribute__((noinline)) Word fill(Word *dst) {
  dst[0] = 0x123456789abcdef0UL;
  Word x = check(7, 7);
  dst[1] = 7;
  dst[2] = 0x123456789abcdef0UL;
  dst[3] = 0;
  return x;
}

int main() {
  Word words[4] = {1, 2, 3, 4};
  return fill(words) != 15 || words[0] != 0x123456789abcdef0UL ||
         words[1] != 7 || words[2] != words[0] || words[3] != 0;
}
