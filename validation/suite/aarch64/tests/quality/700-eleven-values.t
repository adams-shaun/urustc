// A call keeps x19 to x29, so eleven values can stay in registers across it. A
// function without a frame pointer has x29 for one of them, and the eleven
// registers and the return address are six pairs.
extern "C" {
typedef unsigned long word;
word ask(word);

word many(const word* a) {
    word b = a[0], c = a[1], d = a[2], e = a[3], f = a[4], g = a[5];
    word h = a[6], i = a[7], j = a[8], k = a[9], l = a[10];
    word r = ask(b);
    return ((((r * b + c) * d + e) * f + g) * h + i) * j + k * l;
}
}
