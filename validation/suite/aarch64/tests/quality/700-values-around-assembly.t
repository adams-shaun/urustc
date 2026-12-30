// An assembly statement takes its operands and what it changes from the
// registers that calls may change. A value that is live there has to be in
// another one, but the values of the inner loops are gone by then.
extern "C" {
typedef unsigned long word;

#define MIX(a, b, c)                                                           \
    a += b;                                                                    \
    c ^= a;                                                                    \
    b = b << 13 | b >> 51

word stir(const word* a, word n, word rounds) {
    word total = 0;
    for (word i = 0; i < n; ++i, a += 12) {
        word b = a[0], c = a[1], d = a[2], e = a[3], f = a[4], g = a[5];
        word h = a[6], j = a[7], k = a[8], l = a[9], m = a[10], o = a[11];
        for (word r = 0; r < rounds; ++r) {
            MIX(b, f, k);
            MIX(c, g, l);
            MIX(d, h, m);
            MIX(e, j, o);
            MIX(k, b, g);
            MIX(l, c, h);
            MIX(m, d, j);
            MIX(o, e, f);
        }
        total += b ^ c ^ d ^ e ^ f ^ g ^ h ^ j ^ k ^ l ^ m ^ o;
        asm volatile("" : : "r"(&total) : "memory");
    }
    return total;
}

// Each statement leaves other values in the registers it names, which the sums
// before, between and after them may use.
word mixed(const word* a, word n) {
    word sum = 0, last = 1;
    double scale = 3;
    for (word i = 0; i < n; ++i) {
        word x = a[i], y = x ^ last, z = x + 2 * y, w = y - z;
        word t = (x & y) + (z | w) + (x ^ z) + (y & w), u;
        asm("mov x0, #-1\n mov x1, x0\n mov x12, x0\n mov x20, x0\n"
            "movi v0.2d, #0\n movi v20.2d, #0\n eor %0, %1, %2"
            : "=&r"(u) : "r"(t), "r"(z)
            : "x0", "x1", "x12", "x20", "v0", "v20");
        scale = scale * 2 - (double)(u & 3);
        word p = u + x, q = u ^ y, r = p * q + w;
        register word first asm("x2") = r;
        register word second asm("x3") = p;
        asm("add x2, x2, x3\n neg x3, x3" : "+r"(first), "+r"(second));
        last = first ^ q;
        sum += last + second + (word)(long)scale;
    }
    return sum;
}
}
