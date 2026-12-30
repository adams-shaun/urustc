#include <cmath>
#include <cstdio>
#include <cstring>
typedef float Floats __attribute__((vector_size(16)));
typedef double Doubles __attribute__((vector_size(16)));
extern "C" double from_wide(const long*);
extern "C" double from_narrow(const int*);
extern "C" long truncated(double);
extern "C" int rounded(const float*);
extern "C" int order(double, const double*);
extern "C" int less(Floats, Floats);
extern "C" int not_less(Floats, const Floats*);
extern "C" float sum(Floats);
extern "C" Doubles halves(const double*, const double*);
extern "C" int lanes(Floats, int);
extern "C" long position(const char*, long, char);
extern "C" int same(const char*, const char*, long);
extern "C" int second(const short*);

int main() {
    // The upper half would change the number if 64 bits were read.
    const int pair[] = {-7, 1};
    long wide;
    std::memcpy(&wide, pair, sizeof wide);
    if (from_narrow(pair) != -7) return 1;
    if (from_wide(&wide) != 8589934585.0) return 2;
    if (truncated(-8589934585.75) != -8589934585) return 3;
    const float halfway = 2.5f;
    if (rounded(&halfway) != 2) return 4;

    const double two = 2, nan = NAN;
    if (order(1, &two) != 1 || order(2, &two) != 2 || order(3, &two) != 0) return 5;
    if (order(1, &nan) != 7) return 6;
    const Floats left = {1, NAN, 3, -4}, right = {2, 5, 3, -5};
    if (less(left, right) != 1) return 7;
    if (not_less(left, &right) != 14) return 8;

    const Floats values = {1, 20, 300, 4000};
    if (sum(values) != 4321) return 9;
    const double low = 1.5, high = -2.5;
    const Doubles both = halves(&low, &high);
    if (both[0] != low || both[1] != high) return 10;
    unsigned short words[8] = {1, 2, 3, 4, 5, 6, 7, 8};
    Floats packed;
    std::memcpy(&packed, words, sizeof packed);
    if (lanes(packed, 1000) != 1000 * 65536 + 2) return 11;

    if (position("operands", 8, 'a') != 4) return 12;
    if (!same("strings", "strings", 7) || same("strings", "strongs", 7)) return 13;
    const short shorts[] = {10, -20, 30};
    if (second(shorts) != 0xffec) return 14;
    std::puts("vector numbers and strings passed");
}
