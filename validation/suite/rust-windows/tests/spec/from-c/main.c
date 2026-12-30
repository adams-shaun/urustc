#include <stdint.h>
#include <stdio.h>

struct point { float x, y; };
struct color { unsigned char parts[3]; };
struct report { uint64_t size, calls, failed; };

double all_of(unsigned char a, double b, struct color c, struct point d, signed char e, float f,
              struct color g, struct point h, _Bool i, long j);
int write_point(int (*print)(char *, size_t, const char *, ...), char *text, size_t size,
                struct point point);
double sum_of(int count, ...);
struct report report(uint64_t size, uint64_t parts);
struct point turned(struct point point);
uint64_t calls_elsewhere(void);
extern const int VERSION;

static void show(struct report report) {
    printf("%d %d %d\n", (int)report.size, (int)report.calls, (int)report.failed);
}

int main(void) {
    char text[64];
    struct color color = {{1, 2, 3}};
    struct point point = {1.25f, -2.5f};
    double all = all_of(200, 0.5, color, point, -5, 0.25f, color, point, 1, -70000);
    printf("%.2f %d\n", all, color.parts[0]);
    printf("%d\n", write_point(snprintf, text, sizeof text, point));
    printf("%s\n", text);
    printf("%.3f\n", sum_of(3, 2, 0.5, -3, 1.5, 100, 0.125));
    point = turned(point);
    printf("%.2f %.2f\n", point.x, point.y);
    show(report(75, 3));
    show(report(75, 0));
    printf("%d\n", (int)calls_elsewhere());
    printf("%d\n", VERSION);
    return 0;
}
