// Eleven registers survive a call. An address of a variable takes two
// instructions to build, one in the frame or a small number takes one. When the
// registers run out, these need no place on the stack: build them again where they
// are read.
extern "C" {
typedef unsigned long word;
static word table[64], limit;
word next(word);
void report(const word*, const word*, word);

word crowded(const word* p, word a, word b, word c, word d, word e, word f, word g) {
    word h = next(a), i = next(b), j = next(c), k = next(d);
    for (word n = 0; n < 40; ++n) {
        const word v = next(p[n]);
        a += v ^ b;
        b += v + c;
        c ^= v + d;
        d += v ^ e;
        e += v ^ f;
        f ^= v + g;
        g += h ^ v;
        h += i + v;
        i ^= j + v;
        j += k ^ v;
        k += a ^ v;
        if (__builtin_expect(v > 1000, 0)) report(table, &limit, 77);
        if (__builtin_expect(v > 900, 0)) report(&limit, table, 78);
    }
    return a ^ b ^ c ^ d ^ e ^ f ^ g ^ h ^ i ^ j ^ k;
}
word filled(word*, word);

word in_frame(const word* p, word a, word b, word c, word d, word e, word f, word g) {
    word h = next(a), i = next(b), j = next(c), k = next(d);
    word own[4];
    for (word n = 0; n < 40; ++n) {
        const word v = filled(own, p[n]);
        a += v ^ b;
        b += v + c;
        c ^= v + d;
        d += v ^ e;
        e += v ^ f;
        f ^= v + g;
        g += h ^ v;
        h += i + v;
        i ^= j + v;
        j += k ^ v;
        k += a ^ filled(own, v);
        if (v > 1000) k += filled(own, a);
        if (v > 900) k += filled(own, b);
    }
    return a ^ b ^ c ^ d ^ e ^ f ^ g ^ h ^ i ^ j ^ k;
}
}
