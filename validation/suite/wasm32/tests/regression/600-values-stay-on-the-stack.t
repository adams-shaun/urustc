// A value that is read once, where it is wanted next, needs no local. It
// stays on the operand stack, also below other values, over a call and over
// a branch that leaves. A value that is read again goes to its local with
// one instruction. What a branch passes over must still be stored for the
// way that takes it.
extern "C" __attribute__((noinline)) int step(int x) { return x * 3 + 1; }
extern "C" __attribute__((noinline)) int nested(int a, int b, int c) {
    int left = a * b;
    int right = c - b;
    int low = left ^ right;
    int high = a + c;
    return low * high;
}
extern "C" __attribute__((noinline)) int calls(int a, int b) {
    int first = step(a);
    int second = step(b);
    return step(first - second);
}
extern "C" __attribute__((noinline)) int shared(int a, int b) {
    int product = a * b;
    return (product + 5) ^ product;
}
extern "C" __attribute__((noinline)) int either(const int* p, int n) {
    int first = p[0];
    int sum = first + n;
    if (n > 3) return first - n;
    return sum * first + sum;
}
extern "C" __attribute__((noinline)) int before_store(int* p, int a) {
    int old = p[0];
    p[0] = a;
    return old - p[1];
}
extern "C" __attribute__((noinline)) int passed_over(const int* p, int a, int n) {
    int place = a & 1;
    int other = a - n;
    int value = p[place] ^ other;
    if (n > 3) return step(place);
    return step(value);
}
int main() {
    int data[2] = {7, 9};
    if (nested(3, 5, 11) != (15 ^ 6) * 14) return 1;
    if (calls(4, 2) != (13 - 7) * 3 + 1) return 2;
    if (shared(6, 7) != (47 ^ 42)) return 3;
    if (either(data, 4) != 3 || either(data, 2) != 9 * 7 + 9) return 4;
    if (before_store(data, 1) != -2 || data[0] != 1) return 5;
    if (passed_over(data, 7, 4) != 4 || passed_over(data, 7, 3) != 40) return 6;
    return 0;
}
