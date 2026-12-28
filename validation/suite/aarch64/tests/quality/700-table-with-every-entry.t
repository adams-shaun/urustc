// Three bits are less than 8. A table with an entry for each of these values,
// also for those without a case, has no range to test.
extern "C" [[gnu::noinline]] long low(unsigned long key, long x) {
    switch (key & 7) {
    case 1: return x + 1;
    case 2: return x * 3;
    case 3: return x ^ 77;
    case 4: return x << 3;
    case 6: return x - 9;
    case 7: return x & 6;
    default: return x | 128;
    }
}
// Six bits would need a table that is mostly the default.
extern "C" [[gnu::noinline]] long wide(unsigned long key, long x) {
    switch (key & 63) {
    case 1: return x + 1;
    case 2: return x * 3;
    case 3: return x ^ 77;
    case 4: return x << 3;
    case 6: return x - 9;
    case 7: return x & 6;
    default: return x | 128;
    }
}
int main() {
    static long const expected[] = {133, 6, 15, 72, 40, 133, -4, 4};
    for (unsigned long key = 0; key < 200; ++key) {
        if (low(key, 5) != expected[key & 7]) return 1;
        if (wide(key, 5) != ((key & 63) < 8 ? expected[key & 7] : 133)) return 2;
    }
    return 0;
}
