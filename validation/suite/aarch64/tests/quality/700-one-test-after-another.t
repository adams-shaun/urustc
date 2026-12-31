// `ccmp` compares only if the comparison before it left the answer open. Otherwise
// it sets the flags to those of the known answer. So a chain of tests needs no
// register for a truth value, if nothing between them changes the flags.
extern "C" {
typedef unsigned long word;
struct Box {
    long left, right, top;
};

// Each bound is read when its test needs it. All reads can come first.
long inside(const Box* box, long x, long y) {
    return ((x >= box->left) & (x < box->right) & (y >= box->top)) ? x : y;
}
// The tests of an `or` go on as long as nothing was true.
int either(long a, long b, long c, long d) {
    return (a == 3) | (b < c) | (d == 9);
}
// A test that was turned around first.
int except(long a, long b) {
    return (a == 3) & !(b == 9);
}
// The first outcome is a number that is returned as well.
long read_twice(long x, long y, long z) {
    int less = x < y;
    return (less & (x + z < 100)) ? z : less;
}
}
