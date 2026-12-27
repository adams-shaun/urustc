// A switch over an enum with a case for every enumerator has a default that
// nothing reaches. Its table then has no range to test. Without a table, the
// last case is what is left after the others.
enum Op : unsigned char { add, times, flip, shift, less, mask, set };
extern "C" [[gnu::noinline]] long apply(Op op, long x) {
    switch (op) {
    case add: return x + 1;
    case times: return x * 3;
    case flip: return x ^ 77;
    case shift: return x << 3;
    case less: return x - 9;
    case mask: return x & 6;
    case set: return x | 8;
    }
    __builtin_unreachable();
}
extern "C" [[gnu::noinline]] long three(int which, long x) {
    switch (which) {
    case 10: return x * 5;
    case 200: return x / 3;
    case 3000: return x ^ 77;
    default: __builtin_unreachable();
    }
}
// Here other values do occur.
extern "C" [[gnu::noinline]] long known(Op op, long x) {
    switch (op) {
    case add: return x + 1;
    case times: return x * 3;
    case flip: return x ^ 77;
    case shift: return x << 3;
    case less: return x - 9;
    case mask: return x & 6;
    case set: return x | 8;
    default: return -x;
    }
}
int main() {
    static const long of[7] = {51, 150, 127, 400, 41, 2, 58};
    for (int i = 0; i < 7; ++i)
        if (apply(Op(i), 50) != of[i] || known(Op(i), 50) != of[i]) return 1 + i;
    if (known(Op(7), 50) != -50 || known(Op(255), 50) != -50) return 10;
    if (three(10, 50) != 250 || three(200, 50) != 16 || three(3000, 50) != 127) return 11;
    return 0;
}
