// A register that holds a constant still holds it when the next instruction asks
// for the same one, unless something has written it or a jump leads there. What
// follows a table of jumps is known, too: a register that none of its targets reads
// is free before the jump.
extern "C" {
typedef unsigned long word;
struct Row {
    // 56 bytes, a multiple that no shift with an addition gives.
    long left, middle, right, rest[4];
};

long rows(const Row* row, word a, word b, word c) {
    return row[a].left + row[b].middle * row[c].right;
}
word mixed(word a, word b) {
    a = (a ^ a >> 32) * 0xf1357aea2e62a9c5ul;
    return (a ^ b) * 0xf1357aea2e62a9c5ul;
}
// The constant for the product is not needed once DUP repeats the byte.
int next(int);
int found(const word* group, unsigned char tag, unsigned kind) {
    const word all = tag * 0x0101010101010101ul, other = *group ^ all;
    const word none = (other - 0x0101010101010101ul) & ~other & 0x8080808080808080ul;
    switch (kind) {
    case 0: return next(1);
    case 1: return none != 0;
    case 2: return next(tag);
    case 3: return 40;
    case 4: return tag + 3;
    case 5: return next(5) + 1;
    case 6: return (int)(none >> 7);
    }
    return 0;
}
}
