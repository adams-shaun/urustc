// Live-result bitwise and arithmetic operations supply zero-test flags directly
// via ANDS, BICS, ADDS and SUBS (equality only for ADD/SUB so signed overflow
// keeps its separate CMP). Signed zero branches on 32- and 64-bit values test
// the sign bit with TBZ/TBNZ. Base updates paired with cancelling offsets fold
// into post-indexed and pre-indexed loads and stores.
extern "C" {
void side_effect(long);

long live_and_eq(long a, long b, long* out) {
    long m = a & b;
    *out = m;
    return m == 0 ? 1 : m + 2;
}

long live_bic_eq(long a, long b, long* out) {
    long m = a & ~b;
    *out = m;
    return m == 0 ? 9 : m + 1;
}

long live_sub_eq(long a, long b, long* out) {
    long d = a - b;
    *out = d;
    return d == 0 ? 7 : d + 3;
}

long live_add_eq(long a, long b, long* out) {
    long s = a + b;
    *out = s;
    return s == 0 ? 5 : s + 4;
}

long live_sub_overflow_lt(long a, long b, long* out) {
    long d = a - b;
    *out = d;
    return d < 0 ? 1 : 2;
}

int sign_branch_i32(int x) {
    if (x < 0) side_effect(x);
    return x + 1;
}

long sign_branch_i64(long x) {
    if (x >= 0) side_effect(x);
    return x + 1;
}

long sum_post_inc(const long* p, unsigned long n) {
    long sum = 0;
    if (n == 0) return 0;
    do {
        long v = *p;
        p += 1;
        sum += v;
    } while (--n != 0);
    return sum;
}

long sum_step_back(const long* p, unsigned long n) {
    long sum = 0;
    if (n == 0) return 0;
    do {
        p -= 1;
        sum += p[1];
    } while (--n != 0);
    return sum;
}

long sum_step_fwd(const long* p, unsigned long n) {
    long sum = 0;
    if (n == 0) return 0;
    do {
        p += 1;
        sum += p[-1];
    } while (--n != 0);
    return sum;
}
}
