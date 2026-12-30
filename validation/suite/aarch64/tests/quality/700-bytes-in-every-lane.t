// A vector register often has the same byte in every place, to compare eight
// bytes at once. The product of the byte and 0x0101010101010101 is one `dup`.
// `movi` makes a constant whose bytes are all equal, or are 0 and 255.
extern "C" {
typedef unsigned char byte;
typedef unsigned long word;

static double bits(word n) {
    union {
        word bits;
        double number;
    } u;
    u.bits = n;
    return u.number;
}
double every_place(byte tag) {
    return bits(tag * 0x0101010101010101ul);
}
// The byte is the top one of a word here.
double from_a_hash(word hash) {
    return bits((hash >> 57) * 0x0101010101010101ul);
}
// This number is no byte, so its product has other bytes than the lowest.
double not_a_byte(word n) {
    return bits(n * 0x0101010101010101ul);
}
double all_ones() {
    return bits(~0ul);
}
double top_bits() {
    return bits(0x8080808080808080ul);
}
double some_places() {
    return bits(0xff00ff0000ffff00ul);
}
}
