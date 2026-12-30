// Disjoint stack slots across CFG branches share frame space while indirect
// call-result slots and simultaneously live slots stay separate. Identical
// cold or branch-only tail sequences merge into a single shared suffix.
extern "C" void fill_and_mix(long* buf, int seed);
extern "C" long reduce_buf(const long* buf);
extern "C" [[noreturn]] void report_err(int code, int kind);

struct Big4 {
    long a, b, c, d;
};
extern "C" Big4 make_big(long seed);
extern "C" long use_big_and_buf(const Big4* big, const long* buf);

extern "C" {
long disjoint_branch_slots(int mode, int seed) {
    if (mode == 0) {
        long a[32];
        fill_and_mix(a, seed);
        return reduce_buf(a);
    } else if (mode == 1) {
        long b[32];
        fill_and_mix(b, seed + 1);
        return reduce_buf(b);
    } else {
        long c[32];
        fill_and_mix(c, seed + 2);
        return reduce_buf(c);
    }
}

long live_and_call_result(long seed) {
    long buf[8];
    fill_and_mix(buf, (int)seed);
    Big4 big = make_big(seed + 10);
    return use_big_and_buf(&big, buf);
}

int merged_error_tails(int a, int b, int c, int d) {
    if (a < 0) {
        report_err(42, 7);
    }
    if (b < 0) {
        report_err(42, 7);
    }
    if (c < 0) {
        report_err(42, 7);
    }
    if (d < 0) {
        report_err(42, 7);
    }
    return a + b + c + d;
}

long merged_branch_returns(int x, long a, long b) {
    if (x == 1) {
        long t = (a ^ 0x55) + b * 3;
        return (t ^ (t >> 5)) + 19;
    }
    if (x == 2) {
        long t = (a ^ 0x55) + b * 3;
        return (t ^ (t >> 5)) + 19;
    }
    if (x == 3) {
        long t = (a ^ 0x55) + b * 3;
        return (t ^ (t >> 5)) + 19;
    }
    return a - b;
}
}
