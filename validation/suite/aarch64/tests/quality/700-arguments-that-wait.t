// Arguments that are needed only at the end wait on the stack, since the loop
// needs the registers that calls keep. The first eight arrive in registers
// next to each other, so one instruction can store two of them.
extern "C" {
typedef unsigned long word;
word ask(word);

word eight(word a, word b, word c, word d, word e, word f, word g, word h, const word* p) {
    word r = ask(a);
    word s = ask(r);
    word i = p[0], j = p[1], k = p[2], l = p[3], m = p[4], n = p[5], o = p[6], q = p[7];
    for (word x = 0; x < b; ++x) {
        s += ask(s ^ i) * j;
        s ^= ask(s + k) * l;
        s += ask(s ^ m) * n;
        s ^= ask(s + o) * q;
        s += ask(s ^ i) * j;
        s ^= ask(s + k) * l;
        s += ask(s ^ m) * n;
        s ^= ask(s + o) * q;
    }
    return ((r * c + d) ^ (s * e + f)) * g + h;
}
}
