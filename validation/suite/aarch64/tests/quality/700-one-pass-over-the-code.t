// Neighbouring instructions that one instruction can replace, once the
// registers are known: a value is tested, cut, moved or inverted where the
// instruction before or after it can do that as well.
extern "C" {
typedef unsigned char byte;
typedef unsigned int half;
typedef unsigned long word;

// `and` can set the flags itself.
word masked(word a, word b, word c) {
    return a & b ? c : 0;
}
// The remainder by a power of two is a mask.
word below_eight(word a) {
    return a % 8;
}
half below_sixteen(half a) {
    return a % 16 + 1;
}
// One of three numbers: less, equal or greater.
int order(word a, word b) {
    return (a > b) - (a < b);
}
// Compares a byte with the ends of a range. The difference needs no cut to
// eight bits: below the range it is a large number either way.
bool small_letter(const byte* p, word i) {
    return p[i] >= 'a' && p[i] <= 'z';
}
// `cmn` adds one to find the largest number of 32 bits.
bool top_half_full(word a) {
    return a >> 32 == 0xffffffff;
}
}
