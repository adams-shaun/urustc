// The ways back to the head of a loop that carry the same values on can meet
// first: one place moves them, and the others jump there. An outcome that is
// known where a test asks for it needs no branch.
typedef unsigned long word;
extern "C" {
extern word seen[8];

// Three ways skip a byte, and each of them hands on the same three numbers.
word words_in(const unsigned char* text, word count) {
    word words = 0, inside = 0, last = 0, column = 0;
    for (word at = 0; at < count; ++at) {
        const unsigned char c = text[at];
        ++column;
        if (c == ' ') {
            inside = 0;
            continue;
        }
        if (c == '\t') {
            inside = 0;
            column = (column + 7) & ~7ul;
            continue;
        }
        if (c == '\n') {
            inside = 0;
            last = column;
            column = 0;
            continue;
        }
        if (c < ' ')
            continue;
        if (!inside)
            ++words;
        inside = 1;
        seen[c & 7] += column;
    }
    return words * 1000 + last * 10 + column;
}

// The flag says how the exchange ended, and each way knows that already.
word take(word* lock, word wanted) {
    word free = 0;
    const bool got = __atomic_compare_exchange_n(lock, &free, wanted, false, __ATOMIC_ACQUIRE, __ATOMIC_RELAXED);
    if (!got)
        return free;
    seen[0] = wanted;
    return 0;
}
}
