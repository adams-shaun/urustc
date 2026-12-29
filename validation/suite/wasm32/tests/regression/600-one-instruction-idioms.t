// Two opposite shifts are one rotation, a multiplication by a power of two
// is a shift, and a comparison with zero has an instruction of its own. A
// shift takes its count modulo the width, and a store of a byte leaves out
// the upper bits, so neither needs a mask before.
typedef unsigned long long wide;
extern "C" __attribute__((noinline)) unsigned turned(unsigned x) { return x << 5 | x >> 27; }
extern "C" __attribute__((noinline)) wide turned_wide(wide x) { return x >> 13 | x << 51; }
extern "C" __attribute__((noinline)) unsigned not_turned(unsigned x) { return x << 5 | x >> 26; }
extern "C" __attribute__((noinline)) unsigned scaled(unsigned x) { return x * 64; }
extern "C" __attribute__((noinline)) unsigned divided(unsigned x) { return x / 32 + x % 32; }
extern "C" __attribute__((noinline)) unsigned masked_count(unsigned x, unsigned n) { return x >> (n & 31); }
extern "C" __attribute__((noinline)) wide masked_wide(wide x, unsigned n) { return x << (n & 63); }
extern "C" __attribute__((noinline)) unsigned short_mask(unsigned x, unsigned n) { return x >> (n & 15); }
extern "C" __attribute__((noinline)) void bytes(unsigned char* p, unsigned x) {
    p[0] = (unsigned char)(x & 255);
    p[1] = (unsigned char)(x >> 8 & 255);
}
extern "C" __attribute__((noinline)) bool is_zero(unsigned x) { return x == 0; }
extern "C" __attribute__((noinline)) bool any(wide x) { return x != 0; }
extern "C" __attribute__((noinline)) int branch_any(wide x, int a, int b) {
    if (x != 0) a += b * b;
    return a;
}
int main() {
    if (turned(0x90000001u) != 0x32u || turned_wide(0x2001) != (1 | 1ull << 51)) return 1;
    if (not_turned(0x90000001u) != 0x24u) return 2;
    if (scaled(0x04000003u) != 192 || divided(100) != 7) return 3;
    if (masked_count(256, 36) != 16 || masked_wide(3, 65) != 6 || short_mask(256, 20) != 16) return 4;
    unsigned char out[3] = {9, 9, 9};
    bytes(out, 0x12345);
    if (out[0] != 0x45 || out[1] != 0x23 || out[2] != 9) return 5;
    if (!is_zero(0) || is_zero(256) || any(0) || !any(1ull << 40)) return 6;
    if (branch_any(0, 1, 3) != 1 || branch_any(1ull << 32, 1, 3) != 10) return 7;
    return 0;
}
