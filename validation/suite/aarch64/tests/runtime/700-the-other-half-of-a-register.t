// A number of 32 bits may have anything in the upper half of its register. That
// half counts as soon as one reader takes all 64 bits.
extern "C" {
typedef unsigned long word;

// The number is cut to 32 bits, and then its zeros are counted in 64. All of it
// is needed once more, so both are in registers.
int zeros_before(word n) {
    word low = (unsigned)n;
    return (low ? __builtin_clzl(low) : 64) + (n >> 63) * 100;
}
int zeros_after(word n) {
    word low = (unsigned)n;
    return (low ? __builtin_ctzl(low) : 64) + (n >> 63) * 100;
}

// Loading two words says something about two registers, not about a third one.
int beside_a_pair(word n, const unsigned* pair) {
    unsigned sum = (pair[0] ^ 3) + (pair[1] ^ 3);
    return sum + (n & 0x3ffffffffffff ? 12 : 13);
}
word cut_beside_a_pair(word n, const unsigned* pair) {
    unsigned sum = (pair[0] ^ 3) + (pair[1] ^ 3);
    return sum + (n & 0xffffffffff);
}
}
