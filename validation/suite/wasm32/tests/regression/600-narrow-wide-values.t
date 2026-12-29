// A 64-bit value whose upper half is always zero needs a local of 32 bits: a
// comparison, a number that was extended, the upper half of another one.
// Operations of such values run in 32 bits. Where all 64 bits count, it is
// extended without its sign, and a signed comparison must not see one.
typedef unsigned long long wide;
#define FUNCTION extern "C" __attribute__((noinline))
FUNCTION int either(int a, int b, int c, int d) { return (a < b) | (c < d); }
FUNCTION int both(unsigned a, unsigned b, wide c, wide d) { return (a < b) & (c != d) ? 7 : 9; }
FUNCTION unsigned upper(wide x) { return (unsigned)(x >> 32) * 3; }
FUNCTION int upper_below(wide x, unsigned limit) { return (long long)(x >> 32) < (long long)limit; }
FUNCTION int extended(unsigned x, unsigned y) { return (long long)x > (long long)y; }
FUNCTION int with_negative(unsigned x) { return (long long)x > -1ll; }
FUNCTION int with_large(unsigned x) { return (wide)x < 0x100000000ull; }
FUNCTION wide sum(unsigned x, unsigned y) { return (wide)x + y; }
FUNCTION wide counted(int a, int b, wide c) { return (wide)(a < b) + (wide)(a == b) * c; }
FUNCTION wide masked(wide x, wide y) { return (x & 0xffffffffull) * (y >> 40); }
FUNCTION int top_bit(wide x) { return (int)(x >> 63); }
FUNCTION int is_empty(wide pair) { return pair >> 32 == 0; }
FUNCTION int kept(unsigned x, wide* out) {
    wide all = x;
    *out = all;
    return all == 5;
}
FUNCTION double small_number(unsigned bits) {
    wide all = bits;
    double number;
    __builtin_memcpy(&number, &all, sizeof number);
    return number;
}
int main() {
    if (either(1, 2, 5, 4) != 1 || either(2, 1, 5, 4) != 0 || either(2, 1, -5, 4) != 1) return 1;
    if (both(1, 2, 1, 1ull << 32) != 7 || both(1, 2, 3, 3) != 9 || both(~0u, 2, 1, 2) != 9) return 2;
    if (upper(0xffffffff00000005ull) != ~0u * 3 || upper(5) != 0) return 3;
    if (upper_below(~0ull, 5) || !upper_below(4ull << 32, 5) || !upper_below(4ull << 32, ~0u)) return 4;
    if (!extended(~0u, 1) || extended(1, ~0u)) return 5;
    if (!with_negative(~0u) || !with_large(~0u)) return 6;
    if (sum(~0u, ~0u) != 0x1fffffffeull) return 7;
    if (counted(1, 2, 9) != 1 || counted(2, 2, 1ull << 40) != 1ull << 40) return 8;
    if (masked(0xffffffffffffffffull, 0xffffff0000000000ull) != 0xffffffffull * 0xffffff) return 9;
    if (top_bit(1ull << 63) != 1 || top_bit(1ull << 62) != 0) return 10;
    if (!is_empty(~0u) || is_empty(1ull << 32)) return 11;
    wide out = 0;
    if (kept(~0u, &out) || out != 0xffffffffull || !kept(5, &out) || out != 5) return 12;
    if (small_number(0) != 0 || !(small_number(~0u) > 0) || small_number(~0u) > 1e-300) return 13;
    return 0;
}
