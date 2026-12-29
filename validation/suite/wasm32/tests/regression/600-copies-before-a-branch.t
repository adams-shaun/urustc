// The way out of a test may have to bring a value along. If the way on does
// not need what was there, store the value first and leave with one
// conditional branch. In a row of tests that leave with the same constant,
// the first store is enough. The bounds leave room for one branch a test.
struct Key {
    int a, b, c, d;
};
extern "C" __attribute__((noinline)) int same(const Key* x, const Key* y) {
    int out;
    if (x->a != y->a) out = 0;
    else if (x->b != y->b) out = 0;
    else if (x->c != y->c) out = 0;
    else out = x->d == y->d ? 2 : 1;
    return out * 5;
}
// Each way out has a constant of its own.
extern "C" __attribute__((noinline)) int kind(int x, int y) {
    int out;
    if (x < 0) out = 3;
    else if (y < 0) out = 7;
    else if (x == y) out = 11;
    else out = x + y;
    return out ^ 1;
}
// The way on still needs the old value of `last`: its copy has to stay
// behind the test.
extern "C" __attribute__((noinline)) int kept(const int* p, int n, int stop) {
    int last = -1, sum = 0;
    for (int i = 0; i < n; ++i) {
        int next = p[i];
        if (next == stop) {
            last = i;
            break;
        }
        if (next & 1) last = next;
        sum += last;
    }
    return sum * 100 + last;
}
int main() {
    const Key k = {1, 2, 3, 4}, a = {0, 2, 3, 4}, b = {1, 0, 3, 4}, c = {1, 2, 0, 4}, d = {1, 2, 3, 0};
    if (same(&k, &k) != 10 || same(&k, &a) != 0 || same(&k, &b) != 0 || same(&k, &c) != 0) return 1;
    if (same(&k, &d) != 5) return 2;
    if (kind(-1, 5) != 2 || kind(1, -5) != 6 || kind(4, 4) != 10 || kind(4, 5) != 8) return 3;
    const int list[5] = {3, 4, 5, 9, 6};
    if (kept(list, 5, 9) != 1103 || kept(list, 3, 9) != 1105 || kept(list, 0, 9) != -1) return 4;
    return 0;
}
