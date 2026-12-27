// A row of a table of tables lies at a constant step behind the table. If the
// index into the row is known to be small and not negative, the address of
// the row is in the memory immediate, and the scaled index is the base. An
// index that may go back from the middle of an array needs the sum, because
// an access adds its immediate without wrapping.
typedef unsigned char byte;
static unsigned rows[4][256];
static byte marks[256];
extern "C" __attribute__((noinline)) void fill(unsigned seed) {
    for (unsigned r = 0; r < 4; ++r)
        for (unsigned i = 0; i < 256; ++i) {
            seed = seed * 1664525u + 1013904223u;
            rows[r][i] = seed;
            marks[i] = (byte)(seed >> 11);
        }
}
extern "C" __attribute__((noinline)) unsigned by_byte(const byte* p) {
    return rows[3][p[0]] ^ rows[2][p[1]] ^ rows[1][p[2]];
}
extern "C" __attribute__((noinline)) unsigned by_top_bits(unsigned word) {
    return rows[2][word >> 24];
}
extern "C" __attribute__((noinline)) unsigned around(int i) {
    const byte* middle = marks + 128;
    return middle[i];
}
extern "C" __attribute__((noinline)) unsigned row_around(int i) {
    const unsigned* row = rows[2];
    return row[i];
}
int main() {
    fill(7);
    const byte picks[3] = {255, 0, 17};
    if (by_byte(picks) != (rows[3][255] ^ rows[2][0] ^ rows[1][17])) return 1;
    if (by_top_bits(0xfe000001u) != rows[2][254]) return 2;
    if (around(-128) != marks[0] || around(-1) != marks[127]) return 3;
    if (around(127) != marks[255]) return 4;
    if (row_around(-1) != rows[1][255] || row_around(3) != rows[2][3]) return 5;
    return 0;
}
