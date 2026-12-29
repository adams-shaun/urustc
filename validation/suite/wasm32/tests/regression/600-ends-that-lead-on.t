// The end of a region may be followed by the end of the one around it, or by
// a branch. What goes there can go on at once, and then nothing needs the
// region any more. The bounds leave room for the regions that are needed.
extern "C" __attribute__((noinline)) int walk(const int* p, int n) {
    int count = 0;
    for (int i = 0; i < n; ++i) {
        int x = p[i];
        if (x > 0) {
            if (x > 10) {
                if (x > 100) {
                    count += 3;
                }
            } else {
                if (x & 1) count += 1;
            }
        }
    }
    return count;
}
extern "C" __attribute__((noinline)) int pick(int a, int b, int c) {
    int out = 0;
    switch (a) {
    case 1:
        if (b > 0) {
            if (c > 0) out = 5;
        }
        break;
    case 2:
        if (b < 0) out = 6;
        break;
    case 3:
        if (c < 0 || b == 9) out = 7;
        break;
    }
    return out + a;
}
int main() {
    const int list[7] = {0, 5, 8, 11, 101, -4, 500};
    if (walk(list, 7) != 7 || walk(list, 0) != 0) return 1;
    if (pick(1, 1, 1) != 6 || pick(1, 1, 0) != 1 || pick(1, 0, 1) != 1) return 2;
    if (pick(2, -1, 0) != 8 || pick(2, 1, 0) != 2 || pick(3, 9, 0) != 10) return 3;
    if (pick(3, 0, -1) != 10 || pick(3, 0, 0) != 3 || pick(8, 1, 1) != 8) return 4;
    return 0;
}
