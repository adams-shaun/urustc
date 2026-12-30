// More values than the registers that a call keeps live through a loop, where
// a call is rare. A register that the call overwrites can hold one of them if
// it is saved before the call and restored after it, which costs nothing in
// the usual iteration. How many calls the function has elsewhere is no matter.
extern "C" {
typedef unsigned long word;
word ask(word);

#define ASK_4(n) n = ask(n); n = ask(n + 1); n = ask(n ^ 2); n = ask(n + 3);
#define ASK_16(n) ASK_4(n) ASK_4(n) ASK_4(n) ASK_4(n)

word large(const word* p, word count) {
    word s = p[0];
    ASK_16(s) ASK_16(s) ASK_16(s) ASK_16(s) ASK_4(s)
    word a = p[1], b = p[2], c = p[3], d = p[4], e = p[5], f = p[6];
    word g = p[7], h = p[8], i = p[9], j = p[10], k = p[11], l = p[12];
    for (word n = 0; n < count; ++n) {
        s = (s * a + b) ^ (s * c + d);
        s = (s * e + f) ^ (s * g + h);
        s = (s * i + j) ^ (s * k + l);
        s = (s * b + a) ^ (s * d + c);
        s = (s * f + e) ^ (s * h + g);
        s = (s * j + i) ^ (s * l + k);
        if (__builtin_expect(s % 1024 == n, 0))
            s = ask(s);
    }
    return s;
}
}
