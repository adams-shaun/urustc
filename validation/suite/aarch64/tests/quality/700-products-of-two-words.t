// The product of two 64-bit numbers has 128 bits, and hash functions use both
// halves. `mul` makes the low one and `umulh` the high one. When one factor is
// a constant that fits in 64 bits, its high half is zero and adds nothing.
extern "C" {
typedef unsigned long word;
typedef unsigned __int128 pair;

word fold(word a, word b) {
    pair p = (pair)a * b;
    return (word)p ^ (word)(p >> 64);
}
word fold_constant(word a) {
    pair p = (pair)a * 0xc2b2ae3d27d4eb4ful;
    return (word)p ^ (word)(p >> 64);
}
word high_constant(word a) {
    return (word)((pair)a * 0xc2b2ae3d27d4eb4ful >> 64);
}
}
