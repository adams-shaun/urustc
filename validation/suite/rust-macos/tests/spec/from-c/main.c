/* The headers of macOS are not everywhere. This is all that the program needs of them. */
typedef unsigned long long u64;
int printf(const char *format, ...);
int snprintf(char *text, unsigned long size, const char *format, ...);

struct point { float x, y; };
struct report { u64 size, calls, failed; };

long long all_of(unsigned char a, unsigned short b, unsigned c, u64 d, signed char e, short f,
                 int g, long long h, unsigned char i, signed char j, unsigned short k, _Bool l,
                 char m, u64 n);
int write_point(int (*print)(char *, unsigned long, const char *, ...), char *text,
                unsigned long size, struct point point);
double sum_of(int count, ...);
struct report report(u64 size, u64 parts);
u64 calls_elsewhere(void);

static void show(struct report report) {
    printf("%llu %llu %llu\n", report.size, report.calls, report.failed);
}

int main(void) {
    char text[64];
    printf("%lld\n", all_of(1, 2, 3, 4, -5, -6, -7, -8, 200, -100, 60000, 1, -3, 1ull << 40));
    printf("%d\n", write_point(snprintf, text, sizeof text, (struct point){1.25f, -2.5f}));
    printf("%s\n", text);
    printf("%.3f\n", sum_of(3, 2, 0.5, -3, 1.5, 100, 0.125));
    show(report(75, 3));
    show(report(75, 0));
    printf("%llu\n", calls_elsewhere());
    return 0;
}
