// `long` has four bytes here. A builtin that has 64 in its name and the answers
// of a comparison of eight-byte lanes need `long long`.
typedef unsigned long long U64;
typedef double Doubles __attribute__((vector_size(16)));
typedef long long Wides __attribute__((vector_size(16)));
typedef long Longs __attribute__((vector_size(16)));
typedef float Floats __attribute__((vector_size(16)));

static_assert(sizeof(__builtin_bswap64(1)) == 8 && sizeof(__builtin_bitreverse64(1)) == 8);
static_assert(__builtin_bswap64(0x1122334455667788ull) == 0x8877665544332211ull);
static_assert(__builtin_bitreverse64(6) == 0x6000000000000000ull);
static_assert(sizeof(Longs) / sizeof(long) == 4);
static_assert(sizeof((Doubles{} < Doubles{})[0]) == 8);
static_assert(sizeof((Longs{} < Longs{})[0]) == 4);

extern "C" int observe() {
  volatile U64 word = 0x123456789abcdef0ull;
  volatile unsigned short narrow = 0x1234;
  if (__builtin_bswap64(word) != 0xf0debc9a78563412ull) return 1;
  if ((unsigned)__builtin_bswap64(word) != 0x78563412u) return 2;
  if (__builtin_bswap64(narrow) != 0x3412000000000000ull) return 3;
  if (__builtin_bitreverse64(word) != 0x0f7b3d591e6a2c48ull) return 4;
  volatile double one = 1, two = 2, three = 3;
  Doubles a = {one, two}, b = {one, three};
  Wides below = a < b, same = a == b;
  if (below[0] != 0 || below[1] != -1 || same[0] != -1 || same[1] != 0) return 5;
  Wides x = {(long long)word, 5}, y = {(long long)word, 6};
  Wides differ = x != y;
  if (differ[0] != 0 || differ[1] != -1) return 6;
  volatile long l = 7;
  Longs p = {l, 2, 3, 4}, q = {l, 2, 9, 4};
  auto equal = p == q;
  if (equal[0] != -1 || equal[1] != -1 || equal[2] != 0 || equal[3] != -1) return 7;
  volatile int at = 1;
  if (below[at] != -1 || equal[at + 1] != 0) return 8;
  Floats f = {1, 2, 3, 4}, g = {4, 3, 3, 1};
  auto less = f < g;
  if (sizeof(less[0]) != 4 || less[0] != -1 || less[2] != 0 || less[3] != 0) return 9;
  return 0;
}
