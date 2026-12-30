// Direct-only internal callees receive normalized narrow integer arguments from
// compiler-generated callers and omit entry zero-extensions, while address-taken
// internal functions preserve them. Entry cleanup keeps history across an
// untargeted entry block, and branch simplification threads decided tests.
extern "C" void note_hit(unsigned long);

__attribute__((noinline))
static unsigned long direct_helper(unsigned char a, unsigned short b, unsigned c, bool flag) {
    unsigned long sum = (unsigned long)a + (unsigned long)b + (unsigned long)c;
    if (flag) note_hit(sum);
    return sum;
}

__attribute__((noinline))
static unsigned long escaped_helper(unsigned char a, unsigned b) {
    return (unsigned long)a + (unsigned long)b;
}

extern "C" {
unsigned long invoke_direct(unsigned char a, unsigned short b, unsigned c, bool flag) {
    return direct_helper(a, b, c, flag);
}

unsigned long (*get_escaped_helper())(unsigned char, unsigned) {
    return &escaped_helper;
}

unsigned long wide_u32_mul(unsigned a, unsigned b) {
    return (unsigned long)a * b;
}

long thread_sign_tests(long a, long b) {
    long x = a;
    if (x < 0) {
        if (b == 0) return -1;
        x = b;
    }
    if (x < 0) return -2;
    return x + 1;
}
}
