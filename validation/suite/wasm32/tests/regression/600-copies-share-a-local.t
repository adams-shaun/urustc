// The end of a loop's round hands the next values to the variables of the
// loop. A next value that is made for its variable alone shares the local,
// and nothing is copied. Two variables that trade their values hold both at
// the same time, so one of them has to wait elsewhere.
extern "C" __attribute__((noinline)) unsigned mixed(const unsigned* p, unsigned n) {
    unsigned a = 1, b = 2;
    for (unsigned i = 0; i < n; ++i) {
        unsigned word = p[i];
        a = (a ^ word) * 16777619u;
        b = b + (a >> 7);
        if (word & 1) b = b * 31 + a;
    }
    return a ^ b;
}
extern "C" __attribute__((noinline)) unsigned traded(unsigned a, unsigned b, unsigned n) {
    while (n--) {
        unsigned old = a;
        a = b;
        b = old;
    }
    return a * 10 + b;
}
extern "C" __attribute__((noinline)) unsigned chained(unsigned n) {
    unsigned before = 0, now = 1;
    while (n--) {
        unsigned next = before + now;
        before = now;
        now = next;
    }
    return before;
}
extern "C" __attribute__((noinline)) unsigned chosen(unsigned a, unsigned b, unsigned which) {
    unsigned value = a;
    if (which > 4) {
        value = b * 3;
        if (which > 9) value += a / 7;
    }
    return value + a;
}
int main() {
    const unsigned words[4] = {3, 8, 1u << 30, 77};
    unsigned a = 1, b = 2;
    for (int i = 0; i < 4; ++i) {
        a = (a ^ words[i]) * 16777619u;
        b += a >> 7;
        if (words[i] & 1) b = b * 31 + a;
    }
    if (mixed(words, 4) != (a ^ b) || mixed(words, 0) != 3) return 1;
    if (traded(1, 2, 0) != 12 || traded(1, 2, 3) != 21 || traded(1, 2, 4) != 12) return 2;
    if (chained(0) != 0 || chained(10) != 55) return 3;
    if (chosen(70, 5, 1) != 140 || chosen(70, 5, 6) != 85 || chosen(70, 5, 10) != 95) return 4;
    return 0;
}
