// Non-power-of-two (2^a + 1) * 2^b element strides lower via shift-add and fold
// the trailing power-of-two scale into register-offset loads/stores. Other 32-bit
// strides use UMADDL/SMADDL without extending the index. Negated operands fold
// into shifted ADD/SUB (LSL only) and MADD/MSUB.
extern "C" {
struct S12 { int a, b, c; };
struct S24 { long a, b, c; };
struct S56 { long a[7]; };

long load24(const S24* p, unsigned long i) { return p[i].a; }
int load12(const S12* p, unsigned long i) { return p[i].a; }
const S24* ptr24(const S24* p, unsigned long i) { return &p[i]; }
const S24* ptr24_signed(const S24* p, int i) { return &p[i]; }
const S56* ptr56_unsigned(const S56* p, unsigned i) { return &p[i]; }
const S56* ptr56_signed(const S56* p, int i) { return &p[i]; }
long mul24(long x) { return x * 24; }
long mul7(long x) { return x * 7; }
long neg_add_lsl(long base, long x) { return base + ((-x) << 3); }
long neg_sub_lsl(long base, long x) { return base - ((-x) << 2); }
long neg_add_asr(long base, long x) { return base + ((-x) >> 3); }
long neg_madd(long acc, long x, long y) { return acc + (-x) * y; }
long neg_msub(long acc, long x, long y) { return acc - (-x) * y; }
}
