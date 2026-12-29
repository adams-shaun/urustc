// A module holds one copy of a function that is too large to repeat. Each of
// the callers here has a call, which is a few instructions, and not another
// copy of the steps.
typedef unsigned word;
#define FUNCTION extern "C" __attribute__((noinline))
static word mixed(const word* from, word count, word seed) {
    word a = seed, b = seed ^ 0x9e3779b9u;
    if (count > 7) {
        a = (a + from[0]) * 0xcc9e2d51u;
        b = (b ^ from[1]) * 0x1b873593u;
        a = (a << 7 | a >> 25) + from[2];
        b = (b << 11 | b >> 21) - from[3];
        a = (a ^ from[4]) * 0xc2b2ae35u + b;
        b = (b + from[5]) * 0x27d4eb2fu ^ a;
        a = (a << 5 | a >> 27) - from[6];
        b = (b << 17 | b >> 15) + from[7];
    } else if (count > 1) {
        a = (a - from[0]) ^ from[1];
        b = b * 5 + from[0];
    }
    a ^= b >> 13;
    b += a * 0x85ebca6bu;
    return a ^ b ^ b >> 16;
}
FUNCTION word first(const word* from) { return mixed(from, from[8], 1); }
FUNCTION word second(const word* from) { return mixed(from + 1, from[9], 2) + 3; }
FUNCTION word third(const word* from, word count) { return mixed(from, count, 3) & 0xff; }
FUNCTION word fourth(const word* from, word count) { return count ? mixed(from, count, count) : 4; }
int main() {
    static const word words[] = {3, 1, 4, 1, 5, 9, 2, 6, 5, 8};
    if (first(words) != mixed(words, 5, 1)) return 1;
    if (second(words) != mixed(words + 1, 8, 2) + 3) return 2;
    if (third(words, 2) != (mixed(words, 2, 3) & 0xff) || third(words, 0) != (mixed(words, 0, 3) & 0xff)) return 3;
    if (fourth(words, 0) != 4 || fourth(words, 8) != mixed(words, 8, 8)) return 4;
    return first(words) == second(words) ? 5 : 0;
}
