// A vector register holds 16 bytes and one instruction moves two of them. Up to
// 256 bytes need no loop. A loop should move more than one pair each round.
extern "C" {
typedef unsigned char byte;
struct Middle {
    byte at[208];
};
struct Large {
    byte at[1024];
};
struct Odd {
    byte at[379];
};

void middle(Middle* to, const Middle* from) {
    *to = *from;
}
void large(Large* to, const Large* from) {
    *to = *from;
}
// What the rounds leave: one pair, one vector and eleven bytes.
void odd(Odd* to, const Odd* from) {
    *to = *from;
}
// The two places may share bytes in either direction.
void shared(byte* to, const byte* from) {
    __builtin_memmove(to, from, 379);
}
void cleared(Odd* to) {
    *to = Odd();
}
}
