// A branch to where control gets anyway is not needed, and neither is a
// block that nothing branches to. A test that jumps over another jump is
// one jump with the test turned round. The bounds leave room for every
// block that some branch needs.
extern "C" __attribute__((noinline)) int first_of(const unsigned char* p, int n, int wanted) {
    for (int i = 0; i < n; ++i) {
        if (p[i] == wanted) return i;
        if (p[i] == 0) break;
    }
    return -1;
}
extern "C" __attribute__((noinline)) int sorted(int x) {
    int out = x;
    if (x < 0) out = -x;
    if (out > 100) out = 100 + (out & 7);
    return out;
}
extern "C" __attribute__((noinline)) int nested_tests(int a, int b, int c) {
    if (a > 0) {
        if (b > 0) {
            if (c > 0) return a * b * c;
            return a - b;
        }
        return a + c;
    }
    return b ^ c;
}
extern "C" __attribute__((noinline)) unsigned rounds(unsigned n) {
    unsigned count = 0;
    for (;;) {
        if (n == 1) return count;
        ++count;
        if (n & 1) {
            n = 3 * n + 1;
            continue;
        }
        n >>= 1;
        if (count > 200) return 0;
    }
}
int main() {
    const unsigned char text[6] = {4, 8, 15, 0, 16, 0};
    if (first_of(text, 6, 15) != 2 || first_of(text, 6, 16) != -1 || first_of(text, 2, 15) != -1) return 1;
    if (sorted(-5) != 5 || sorted(9) != 9 || sorted(-250) != 102) return 2;
    if (nested_tests(2, 3, 4) != 24 || nested_tests(2, 3, 0) != -1) return 3;
    if (nested_tests(2, 0, 4) != 6 || nested_tests(0, 5, 6) != 3) return 4;
    if (rounds(1) != 0 || rounds(27) != 111) return 5;
    return 0;
}
