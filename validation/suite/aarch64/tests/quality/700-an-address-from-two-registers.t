// What an address is made of can be known long before it is read or written. The
// access can add an index by itself, times the size of what it moves.
extern "C" {
typedef unsigned long word;
typedef unsigned char byte;
struct Far {
    int near;
    char gap[9000];
    byte flag, other;
};

// The address is there before the test. Each way has its own access.
long read_or_write(long* p, word i, long* seen) {
    long* at = p + i;
    if (*seen == 3) {
        *at = 5;
        return 1;
    }
    *seen = 3;
    return *at;
}
// No offset in an instruction reaches this far.
int far_flag(const Far* p) {
    return p->flag;
}
// The sum is read twice, so it stays in a register.
long two_reads(const long* p, word i, long* out) {
    const long* at = p + i;
    *out = (long)at;
    return *at;
}
// Loading the byte says how wide it is, also behind the first test. So neither of
// the differences has to be cut to a byte.
int kind(const byte* p) {
    byte c = *p;
    if (c == 95) return 7;
    if ((byte)(c - 48) <= 9) return 3;
    return (byte)(c - 97) <= 25 ? 5 : 1;
}
}
