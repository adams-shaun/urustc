// A store looks at the low bits of the number that it stores, but at all of the
// index. Where one number is both, it has to be cut to its width.
extern "C" {
typedef unsigned long word;

void byte_at_itself(unsigned char* to, word n) {
    unsigned char low = n;
    to[low] = low;
}
void half_at_itself(unsigned short* to, word n) {
    unsigned short low = n;
    to[low] = low;
}
void word_at_itself(unsigned* to, word n) {
    unsigned low = n;
    to[low] = low;
}
void bytes_at_themselves(unsigned char* to, const word* from, int count) {
    for (int i = 0; i < count; ++i) {
        unsigned char low = from[i];
        to[low] = low;
    }
}
}
