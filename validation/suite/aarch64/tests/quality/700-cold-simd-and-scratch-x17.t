// V128 values that cross only rare calls stay in high caller-saved vector
// registers and spill around the cold call site instead of inside hot loops.
// Functions that do not need x17 as a selector scratch reclaim x17 for
// allocation, and cold-call register saving extends across x17 and x18.
typedef unsigned char v16 __attribute__((vector_size(16)));
extern "C" void rare_log(unsigned long);

extern "C" {
unsigned long neon_probe_cold_call(const v16* groups, unsigned long n, v16 needle, unsigned long flag) {
    unsigned long total = 0;
    for (unsigned long i = 0; i < n; ++i) {
        v16 g = groups[i];
        v16 x = g ^ needle;
        unsigned long lane = (unsigned long)x[0] + (unsigned long)x[7] + (unsigned long)x[15];
        if (__builtin_expect(flag == 9999 && i == 3, 0)) {
            rare_log(lane);
        }
        total += lane;
    }
    return total;
}

long many_live_leaf(const long* p) {
    long a0 = p[0], a1 = p[1], a2 = p[2], a3 = p[3];
    long a4 = p[4], a5 = p[5], a6 = p[6], a7 = p[7];
    long a8 = p[8], a9 = p[9], a10 = p[10], a11 = p[11];
    long a12 = p[12], a13 = p[13], a14 = p[14];
    long s = a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7;
    s = (s ^ a8) + (a9 ^ a10) + (a11 ^ a12) + (a13 ^ a14);
    s += (a0 * a14) + (a1 * a13) + (a2 * a12) + (a3 * a11) + (a4 * a10) + (a5 * a9) + (a6 * a8) + (a7 * a0);
    return s;
}

unsigned long cold_call_high_regs(const unsigned long* p, unsigned long n, unsigned long flag) {
    unsigned long s0 = p[0], s1 = p[1], s2 = p[2], s3 = p[3];
    unsigned long s4 = p[4], s5 = p[5], s6 = p[6], s7 = p[7];
    unsigned long s8 = p[8], s9 = p[9], s10 = p[10], s11 = p[11];
    unsigned long acc = 0;
    for (unsigned long i = 0; i < n; ++i) {
        acc += (s0 ^ i) + s1 + s2 + s3 + s4 + s5 + s6 + s7 + s8 + s9 + s10 + s11;
        if (__builtin_expect(flag == 77 && i == 2, 0)) {
            rare_log(acc);
        }
    }
    return acc + s0 + s11;
}
}
